//! OpenCode（`opencode`）原生会话适配器。
//!
//! 所有能力均基于 OpenCode 官方公开接口：
//!  - 创建 / 查询 / 改名 / 删除：官方 HTTP 服务（`opencode serve`）；
//!  - 枚举历史：`opencode session list --format json`；
//!  - 恢复：`opencode --session <id>`（由上层启动逻辑使用）。
//!
//! 适配器只读取会话的元数据（标识、标题、目录、时间），绝不读取任何对话内容。
//!
//! # 会话接口的版本差异（HTTP 405 的真实成因）
//!
//! OpenCode 服务存在两套并行的会话 REST 接口：
//!  - **经典接口**：创建 `POST /session`，查询 `GET /session/{id}`、改名
//!    `PATCH /session/{id}`、删除 `DELETE /session/{id}`；创建通过查询参数
//!    `directory` 指定项目目录，响应为**裸** `Session` 对象；
//!  - **v2 接口**：创建 `POST /api/session` 等；创建通过请求体
//!    `{ "location": { "directory": ... } }` 指定目录，响应为
//!    `{ "data": Session }`（`Session` 的目录字段位于 `location.directory`）。
//!
//! 不同版本 / 连接模式（例如仅挂载 v2 接口的构建）可能只注册其中一套。此时对另一套
//! 路径发起请求不会命中任何 API 路由，而是落到服务的前端静态处理器上；该处理器不接受
//! 该方法，于是返回 **HTTP 405 Method Not Allowed**——这既不是路径拼写错误，也不是
//! 「应把 GET 改成 POST」。
//!
//! 此外 **v2 默认启用 HTTP Basic 认证**：用户名固定为 `opencode`，口令由服务生成并在
//! 启动时打印、或取自 `OPENCODE_SERVER_PASSWORD`。未携带凭据时 `/api/*` 会返回 401，
//! 若将其误判为经典服务并回退到已移除的 `/session`，同样只会得到 405。因此本适配器会在
//! 启动服务时主动指定口令，并在所有请求上附带认证头（经典版本会忽略该头）。
//!
//! 因此本适配器在发起请求前先据实判断服务接口，而不是盲目轮换路径或方法：
//!
//!  1. `GET /api/info`（v2 的 ServerInfo，含 `version`）：命中即认定为 **v2 服务**，
//!     直接使用 `/api/session`。经典 1.19.3 不提供该端点，故不会误判。这一点很关键：
//!     v2 已移除经典 `/session` 接口，若仍按经典接口发起请求，就会命中服务的前端静态
//!     处理器并得到 405；
//!  2. 否则读取服务自带的 OpenAPI 文档（`GET /doc`）据实选择经典 / v2 接口；
//!  3. 文档明确可用但没有会话创建接口时，如实报错；
//!  4. 文档不可用（旧版本或文档非 JSON）时保守回退经典接口，保持既有版本行为不变。
//!
//! 判定只依赖**服务实例实际暴露的端点**，不解析 `opencode --version` 的输出字符串，
//! 因此可兼容「可执行文件 / 服务实例 / API 版本不一致」的情况（例如新二进制连接旧服务）。

use crate::error::AppError;
use serde_json::Value;
use std::time::Duration;

use super::history::HistoryListing;
use super::server;
use super::{diagnostics, http, proc, NativeSessionInfo, ToolContext};

/// 超时分级（秒）：list 15 / create 25 / delete 15 / restore 预检 10；其余操作默认 15。
const LIST_TIMEOUT: Duration = Duration::from_secs(15);
const CREATE_TIMEOUT: Duration = Duration::from_secs(25);
const DELETE_TIMEOUT: Duration = Duration::from_secs(15);
const RESTORE_PRECHECK_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_OP_TIMEOUT: Duration = Duration::from_secs(15);

/// 在临时服务上执行一段操作，结束后可靠终止服务；`timeout` 同时约束服务就绪与实际请求。
fn with_server<T>(
    ctx: &ToolContext,
    timeout: Duration,
    run: impl FnOnce(u16, Option<&str>) -> Result<T, AppError>,
) -> Result<T, AppError> {
    diagnostics::info(
        "opencode",
        &format!(
            "===== 新会话操作开始（VibeAcross {}）=====",
            env!("CARGO_PKG_VERSION")
        ),
    );
    let mut serve = server::start_with_timeout(&ctx.executable, &ctx.working_dir, timeout)?;
    // OpenCode v2 的 `/api/*` 需要 HTTP Basic 认证；经典版本忽略该头。
    let authorization = serve
        .password
        .as_deref()
        .map(|password| http::basic_authorization("opencode", password));
    let outcome = run(serve.port, authorization.as_deref());
    serve.terminate();
    outcome
}

/// 会话 REST 接口风格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SessionApi {
    /// 经典接口：`/session`。
    Classic,
    /// v2 接口：`/api/session`。
    V2,
}

/// 从服务接口文档解析出的会话接口能力。
#[derive(Debug, Clone, Copy)]
struct SessionRoutes {
    api: SessionApi,
    create: bool,
    get: bool,
    rename: bool,
    delete: bool,
}

impl SessionRoutes {
    /// 保守默认：经典接口（历史版本均提供，且含改名 / 删除）。
    fn classic() -> Self {
        Self {
            api: SessionApi::Classic,
            create: true,
            get: true,
            rename: true,
            delete: true,
        }
    }

    /// v2 接口：`/api/session`（经典 `/session` 在 v2 上已移除）。
    fn v2() -> Self {
        Self {
            api: SessionApi::V2,
            create: true,
            get: true,
            rename: true,
            delete: true,
        }
    }

    fn base(&self) -> &'static str {
        match self.api {
            SessionApi::Classic => "/session",
            SessionApi::V2 => "/api/session",
        }
    }

    /// 人类可读的接口风格标签（用于诊断日志）。
    fn label(&self) -> &'static str {
        match self.api {
            SessionApi::Classic => "经典接口（/session）",
            SessionApi::V2 => "v2 接口（/api/session）",
        }
    }

    /// 单个会话的资源路径。
    fn session_path(&self, native_id: &str) -> String {
        format!("{}/{}", self.base(), encode_query(native_id))
    }

    /// v2 响应外层包裹 `{ "data": ... }`。
    fn wraps_data(&self) -> bool {
        self.api == SessionApi::V2
    }
}

/// 读取服务接口文档，解析出可用的会话接口。
///
/// 返回 `Ok(Some)` 表示已确定接口；`Ok(None)` 表示文档可用但未提供任何会话创建接口；
/// `Err` 表示文档不可读取 / 无法解析（调用方据此改用其它证据）。
fn discover_routes_from_doc(
    port: u16,
    authorization: Option<&str>,
    timeout: Duration,
) -> Result<Option<SessionRoutes>, AppError> {
    let response = http::request_with_timeout(
        "127.0.0.1",
        port,
        "GET",
        "/doc",
        None,
        authorization,
        timeout,
    )?;
    if !(200..300).contains(&response.status) {
        diagnostics::warn(
            "opencode",
            &format!("读取文档：GET /doc -> HTTP {}", response.status),
        );
        return Err(AppError::new(
            "NATIVE_API_DISCOVERY",
            format!("读取 OpenCode 接口文档失败（HTTP {}）。", response.status),
        ));
    }
    diagnostics::info(
        "opencode",
        &format!("读取文档：GET /doc -> HTTP {}", response.status),
    );
    let doc: Value = serde_json::from_str(&response.body).map_err(|error| {
        AppError::new(
            "NATIVE_API_DISCOVERY",
            format!("OpenCode 接口文档无法解析：{error}"),
        )
    })?;
    let Some(paths) = doc.get("paths").and_then(Value::as_object) else {
        return Err(AppError::new(
            "NATIVE_API_DISCOVERY",
            "OpenCode 接口文档缺少 paths，无法确认会话接口。",
        ));
    };
    let has = |path: &str, method: &str| {
        paths
            .get(path)
            .and_then(Value::as_object)
            .map(|operations| operations.contains_key(method))
            .unwrap_or(false)
    };

    // 经典接口完整（含改名 / 删除），优先使用。
    let classic = SessionRoutes {
        api: SessionApi::Classic,
        create: has("/session", "post"),
        get: has("/session/{sessionID}", "get"),
        rename: has("/session/{sessionID}", "patch"),
        delete: has("/session/{sessionID}", "delete"),
    };
    if classic.create {
        return Ok(Some(classic));
    }

    let v2 = SessionRoutes {
        api: SessionApi::V2,
        create: has("/api/session", "post"),
        get: has("/api/session/{sessionID}", "get"),
        rename: has("/api/session/{sessionID}", "patch"),
        delete: has("/api/session/{sessionID}", "delete"),
    };
    if v2.create {
        return Ok(Some(v2));
    }

    Ok(None)
}

/// `GET /api/info` 探测结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum V2Probe {
    /// 命中 v2（返回含 `version` 的 ServerInfo）。
    Yes,
    /// 明确不是 v2（如经典版本返回 404 / 405）。
    No,
    /// 端点存在但要求认证（v2 且凭据缺失或未被接受）。
    Unauthorized,
}

/// 探测服务是否为 OpenCode v2。
///
/// v2 的会话 REST 接口整体迁移到 `/api/...`，并新增 `GET /api/info`（返回含 `version`
/// 的 `ServerInfo`）；经典 `/session` 接口在该版本上已被移除。因此 `/api/info` 是区分
/// 「v2 服务」与「经典服务」的可靠依据，且不依赖 `opencode --version` 的字符串输出。
/// 经典 1.19.3 并不提供 `/api/info`（其仅有 `/global/health` 与 `/api/health`），故不会误判。
///
/// v2 默认开启 HTTP Basic 认证：若返回 401，说明端点存在但凭据未被接受，需据此给出
/// 明确的认证诊断，而不是误判为经典服务后回退到已移除的 `/session`（那样只会得到 405）。
fn detect_v2_server(port: u16, authorization: Option<&str>, timeout: Duration) -> V2Probe {
    let response = match http::request_with_timeout(
        "127.0.0.1",
        port,
        "GET",
        "/api/info",
        None,
        authorization,
        timeout,
    ) {
        Ok(response) => response,
        Err(error) => {
            diagnostics::warn(
                "opencode",
                &format!("探测 v2：GET /api/info 请求失败 -> [{}]", error.code),
            );
            return V2Probe::No;
        }
    };
    let version = serde_json::from_str::<Value>(&response.body)
        .ok()
        .and_then(|value| {
            value
                .get("version")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    diagnostics::info(
        "opencode",
        &format!(
            "探测 v2：GET /api/info -> HTTP {}；version={:?}",
            response.status, version
        ),
    );
    if (200..300).contains(&response.status) && version.is_some() {
        V2Probe::Yes
    } else if response.status == 401 || response.status == 403 {
        V2Probe::Unauthorized
    } else {
        V2Probe::No
    }
}

/// 解析本次要使用的会话接口。
///
/// 顺序：
///  1. `GET /api/info` 命中即认定为 v2，直接使用 `/api/session`——避免 v2 服务（若其
///     文档仍残留经典路径）被误判为经典接口，从而对已移除的 `/session` 发起请求得到 405；
///  2. `/api/info` 要求认证（401/403）时，如实报认证失败——这类服务就是 v2，回退经典
///     接口只会得到 405，掩盖真实原因；
///  3. 否则读取服务自带的 OpenAPI 文档（`GET /doc`）据实选择经典 / v2 接口；
///  4. 文档明确可用但没有会话创建接口时，如实报错；
///  5. 文档不可用（旧版本或文档非 JSON）时保守回退经典接口，保持既有版本行为不变。
fn resolve_routes(
    port: u16,
    authorization: Option<&str>,
    timeout: Duration,
) -> Result<SessionRoutes, AppError> {
    match detect_v2_server(port, authorization, timeout) {
        V2Probe::Yes => {
            diagnostics::info(
                "opencode",
                "接口判定：命中 /api/info，使用 v2 接口（/api/session）",
            );
            return Ok(SessionRoutes::v2());
        }
        V2Probe::Unauthorized => {
            diagnostics::warn(
                "opencode",
                "接口判定：/api/info 要求认证（HTTP 401/403）-> NATIVE_AUTH_FAILED",
            );
            return Err(AppError::new(
                "NATIVE_AUTH_FAILED",
                "OpenCode 服务要求身份验证，但当前凭据未被接受。该服务为 v2，请确认 OpenCode 版本与口令设置。",
            ));
        }
        V2Probe::No => {}
    }
    match discover_routes_from_doc(port, authorization, timeout) {
        Ok(Some(routes)) => {
            diagnostics::info(
                "opencode",
                &format!("接口判定：依据 /doc 使用 {}", routes.label()),
            );
            Ok(routes)
        }
        Ok(None) => {
            diagnostics::warn(
                "opencode",
                "接口判定：/doc 可用但未提供会话创建接口 -> NATIVE_API_UNSUPPORTED",
            );
            Err(AppError::new(
                "NATIVE_API_UNSUPPORTED",
                "当前 OpenCode 服务未提供可用的会话接口（已检查 /session 与 /api/session）。该版本或连接模式的接口路径可能不同。",
            ))
        }
        Err(error) => {
            diagnostics::info(
                "opencode",
                &format!(
                    "接口判定：/doc 不可用（[{}]），回退经典接口（/session）",
                    error.code
                ),
            );
            Ok(SessionRoutes::classic())
        }
    }
}

/// 在项目目录下创建一个原生会话。
pub fn create(ctx: &ToolContext, title: Option<&str>) -> Result<NativeSessionInfo, AppError> {
    with_server(ctx, CREATE_TIMEOUT, |port, authorization| {
        create_at_timed(
            port,
            authorization,
            &ctx.working_dir.to_string_lossy(),
            title,
            CREATE_TIMEOUT,
        )
    })
}

#[cfg(test)]
fn create_at(
    port: u16,
    authorization: Option<&str>,
    working_dir: &str,
    title: Option<&str>,
) -> Result<NativeSessionInfo, AppError> {
    create_at_timed(port, authorization, working_dir, title, DEFAULT_OP_TIMEOUT)
}

fn create_at_timed(
    port: u16,
    authorization: Option<&str>,
    working_dir: &str,
    title: Option<&str>,
    timeout: Duration,
) -> Result<NativeSessionInfo, AppError> {
    let routes = resolve_routes(port, authorization, timeout)?;
    if !routes.create {
        return Err(AppError::new(
            "NATIVE_API_UNSUPPORTED",
            "当前 OpenCode 服务未提供会话创建接口。",
        ));
    }

    let (path, body) = create_request(routes, working_dir, title);

    diagnostics::info(
        "opencode",
        &format!(
            "创建会话：目录={}；{}；POST {}",
            diagnostics::redact_path(working_dir),
            routes.label(),
            path.split('?').next().unwrap_or(&path)
        ),
    );
    let response = http::request_with_timeout(
        "127.0.0.1",
        port,
        "POST",
        &path,
        Some(&body),
        authorization,
        timeout,
    )?;
    diagnostics::info(
        "opencode",
        &format!("创建会话响应：HTTP {}", response.status),
    );
    if !(200..300).contains(&response.status) {
        return Err(http_failure(
            "NATIVE_CREATE_FAILED",
            "创建原生会话",
            "POST",
            &path,
            &response,
        ));
    }
    let value = parse_json(&response.body, "原生会话")?;
    let value = unwrap_data(routes, value);
    let info = parse_info(&value)
        .ok_or_else(|| AppError::new("NATIVE_RESPONSE", "原生会话响应缺少标识字段。"))?;
    // 只在服务返回了目录时校验：确认新会话确实落在目标项目目录，避免登记到错误位置。
    if let Some(directory) = info.directory.as_deref() {
        if !directory_matches(working_dir, Some(directory)) {
            return Err(AppError::new(
                "NATIVE_CREATE_FAILED",
                format!(
                    "原生会话创建返回的目录（{directory}）与目标项目目录（{working_dir}）不一致，已放弃登记，以免指向错误位置。"
                ),
            ));
        }
    }
    Ok(info)
}

/// 构造创建会话的请求（路径 + 请求体）。
///
/// 两套接口的目录传递方式不同：经典接口用查询参数 `directory`，v2 用请求体
/// `location.directory`；标题在两套接口中均作为请求体的 `title` 传入（v2 的创建
/// 请求体同样接受可选的 `title`）。
fn create_request(
    routes: SessionRoutes,
    working_dir: &str,
    title: Option<&str>,
) -> (String, String) {
    let title = title.map(str::trim).filter(|value| !value.is_empty());
    match routes.api {
        SessionApi::Classic => (
            format!("/session?directory={}", encode_query(working_dir)),
            match title {
                Some(value) => serde_json::json!({ "title": value }).to_string(),
                None => "{}".to_string(),
            },
        ),
        SessionApi::V2 => {
            let mut body = serde_json::json!({ "location": { "directory": working_dir } });
            if let Some(value) = title {
                body["title"] = Value::String(value.to_string());
            }
            ("/api/session".to_string(), body.to_string())
        }
    }
}

/// 枚举当前项目目录下的历史会话（按更新时间倒序）。
pub fn list(ctx: &ToolContext) -> Result<Vec<NativeSessionInfo>, AppError> {
    let args = vec![
        "session".to_string(),
        "list".to_string(),
        "--format".to_string(),
        "json".to_string(),
    ];
    let output = proc::run_capture(&ctx.executable, &args, &ctx.working_dir, LIST_TIMEOUT)?;
    if output.code != Some(0) {
        let detail = output.stderr.trim();
        let detail = if detail.is_empty() {
            "命令未正常结束。"
        } else {
            detail
        };
        return Err(AppError::new(
            "NATIVE_LIST_FAILED",
            format!("读取原生会话列表失败：{detail}"),
        ));
    }

    let trimmed = output.stdout.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let value: Value = serde_json::from_str(trimmed).map_err(|error| {
        AppError::new("NATIVE_RESPONSE", format!("无法解析原生会话列表：{error}"))
    })?;
    // 经典 CLI 直接输出数组；v2 若包裹为 `{ "data": [...] }` 也一并兼容。
    let array = value
        .as_array()
        .or_else(|| value.get("data").and_then(Value::as_array))
        .ok_or_else(|| AppError::new("NATIVE_RESPONSE", "原生会话列表格式异常。"))?;

    let mut items = Vec::new();
    for entry in array {
        if let Some(info) = parse_info(entry) {
            if directory_matches(
                &ctx.working_dir.to_string_lossy(),
                info.directory.as_deref(),
            ) {
                items.push(info);
            }
        }
    }
    items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(items)
}

/// 带来源状态的枚举：OpenCode 通过 CLI / 服务读取，失败即视为「无法读取」。
pub fn list_with_state(ctx: &ToolContext) -> Result<HistoryListing, AppError> {
    match list(ctx) {
        Ok(items) => Ok(HistoryListing::available(items)),
        Err(_) => Ok(HistoryListing::unreadable()),
    }
}

/// 查询单个原生会话；不存在或不属于当前项目目录时返回 `None`。
pub fn get(ctx: &ToolContext, native_id: &str) -> Result<Option<NativeSessionInfo>, AppError> {
    with_server(ctx, RESTORE_PRECHECK_TIMEOUT, |port, authorization| {
        get_at_timed(
            port,
            authorization,
            &ctx.working_dir.to_string_lossy(),
            native_id,
            RESTORE_PRECHECK_TIMEOUT,
        )
    })
}

#[cfg(test)]
fn get_at(
    port: u16,
    authorization: Option<&str>,
    working_dir: &str,
    native_id: &str,
) -> Result<Option<NativeSessionInfo>, AppError> {
    get_at_timed(
        port,
        authorization,
        working_dir,
        native_id,
        DEFAULT_OP_TIMEOUT,
    )
}

fn get_at_timed(
    port: u16,
    authorization: Option<&str>,
    working_dir: &str,
    native_id: &str,
    timeout: Duration,
) -> Result<Option<NativeSessionInfo>, AppError> {
    let routes = resolve_routes(port, authorization, timeout)?;
    if !routes.get {
        return Err(AppError::new(
            "NATIVE_API_UNSUPPORTED",
            "当前 OpenCode 服务未提供会话查询接口。",
        ));
    }
    let path = routes.session_path(native_id);
    let response = http::request_with_timeout(
        "127.0.0.1",
        port,
        "GET",
        &path,
        None,
        authorization,
        timeout,
    )?;
    if response.status == 404 {
        return Ok(None);
    }
    if !(200..300).contains(&response.status) {
        return Err(http_failure(
            "NATIVE_GET_FAILED",
            "查询原生会话",
            "GET",
            &path,
            &response,
        ));
    }
    let value = parse_json(&response.body, "原生会话")?;
    let value = unwrap_data(routes, value);
    Ok(match parse_info(&value) {
        Some(info) if directory_matches(working_dir, info.directory.as_deref()) => Some(info),
        _ => None,
    })
}

/// 修改原生会话标题（仅标题，不触碰任何对话内容）。
pub fn rename_title(ctx: &ToolContext, native_id: &str, title: &str) -> Result<(), AppError> {
    with_server(ctx, DEFAULT_OP_TIMEOUT, |port, authorization| {
        rename_at_timed(port, authorization, native_id, title, DEFAULT_OP_TIMEOUT)
    })
}

#[cfg(test)]
fn rename_at(
    port: u16,
    authorization: Option<&str>,
    native_id: &str,
    title: &str,
) -> Result<(), AppError> {
    rename_at_timed(port, authorization, native_id, title, DEFAULT_OP_TIMEOUT)
}

fn rename_at_timed(
    port: u16,
    authorization: Option<&str>,
    native_id: &str,
    title: &str,
    timeout: Duration,
) -> Result<(), AppError> {
    let routes = resolve_routes(port, authorization, timeout)?;
    if !routes.rename {
        return Err(AppError::new(
            "NATIVE_API_UNSUPPORTED",
            "当前 OpenCode 服务未提供修改会话标题接口。",
        ));
    }
    let path = routes.session_path(native_id);
    let body = serde_json::json!({ "title": title }).to_string();
    let response = http::request_with_timeout(
        "127.0.0.1",
        port,
        "PATCH",
        &path,
        Some(&body),
        authorization,
        timeout,
    )?;
    if !(200..300).contains(&response.status) {
        return Err(http_failure(
            "NATIVE_RENAME_FAILED",
            "修改原生会话标题",
            "PATCH",
            &path,
            &response,
        ));
    }
    Ok(())
}

/// 删除原生会话。仅用于补偿「会话已创建但未能保存关联」的回滚场景。
pub fn delete(ctx: &ToolContext, native_id: &str) -> Result<(), AppError> {
    with_server(ctx, DELETE_TIMEOUT, |port, authorization| {
        delete_at_timed(port, authorization, native_id, DELETE_TIMEOUT)
    })
}

#[cfg(test)]
fn delete_at(port: u16, authorization: Option<&str>, native_id: &str) -> Result<(), AppError> {
    delete_at_timed(port, authorization, native_id, DEFAULT_OP_TIMEOUT)
}

fn delete_at_timed(
    port: u16,
    authorization: Option<&str>,
    native_id: &str,
    timeout: Duration,
) -> Result<(), AppError> {
    let routes = resolve_routes(port, authorization, timeout)?;
    if !routes.delete {
        return Err(AppError::new(
            "NATIVE_API_UNSUPPORTED",
            "当前 OpenCode 服务未提供删除会话接口。",
        ));
    }
    let path = routes.session_path(native_id);
    let response = http::request_with_timeout(
        "127.0.0.1",
        port,
        "DELETE",
        &path,
        None,
        authorization,
        timeout,
    )?;
    if response.status == 404 {
        return Ok(());
    }
    if !(200..300).contains(&response.status) {
        return Err(http_failure(
            "NATIVE_DELETE_FAILED",
            "删除原生会话",
            "DELETE",
            &path,
            &response,
        ));
    }
    Ok(())
}

/// 创建后首次进入新会话所需的启动参数。
pub fn create_launch_args(native_id: &str) -> Vec<String> {
    vec!["--session".to_string(), native_id.to_string()]
}

/// 恢复既有会话所需的启动参数。
pub fn restore_launch_args(native_id: &str) -> Vec<String> {
    vec!["--session".to_string(), native_id.to_string()]
}

fn parse_json(body: &str, what: &str) -> Result<Value, AppError> {
    serde_json::from_str(body)
        .map_err(|error| AppError::new("NATIVE_RESPONSE", format!("无法解析{what}响应：{error}")))
}

/// v2 接口把结果包裹在 `{ "data": ... }` 中；经典接口则为裸对象。
fn unwrap_data(routes: SessionRoutes, value: Value) -> Value {
    if routes.wraps_data() {
        if let Some(data) = value.get("data") {
            return data.clone();
        }
    }
    value
}

/// 构造包含服务端诊断信息的 HTTP 失败错误（保留状态码、请求方法/路径、`Allow` 头与响应正文）。
fn http_failure(
    code: &str,
    action: &str,
    method: &str,
    path: &str,
    response: &http::HttpResponse,
) -> AppError {
    diagnostics::warn(
        "opencode",
        &format!(
            "HTTP 请求失败：{method} {} -> HTTP {}（{action}）",
            path.split('?').next().unwrap_or(path),
            response.status
        ),
    );
    let mut message = format!(
        "{action}失败（HTTP {}，请求 {method} {path}）。",
        response.status
    );
    if let Some(allow) = response.header("Allow") {
        message.push_str(&format!("服务允许的方法：{allow}。"));
    }
    let detail = sanitize_detail(&response.body);
    if !detail.is_empty() {
        message.push_str(&format!("服务响应：{detail}"));
    }
    // 不在错误消息中输出日志文件路径（系统临时目录包含用户名）；仅提示受控入口。
    message.push_str("（已记录诊断日志，可在「设置 → 诊断日志」中查看或导出。）");
    AppError::new(code, message)
}

/// 将服务响应正文压缩为单行、去除控制字符并限长，避免泄漏无关内容或撑爆提示。
fn sanitize_detail(body: &str) -> String {
    let flattened = body
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !c.is_control())
        .collect::<String>();
    let collapsed = flattened.split_whitespace().collect::<Vec<_>>().join(" ");
    const LIMIT: usize = 300;
    if collapsed.chars().count() > LIMIT {
        let truncated: String = collapsed.chars().take(LIMIT).collect();
        return format!("{truncated}…");
    }
    collapsed
}

/// 从 OpenCode 的会话对象中解析公开元数据。
///
/// 兼容三种字段布局：经典 HTTP 服务的顶层 `directory`、v2 服务的
/// `location.directory`，以及 CLI `session list --format json` 的顶层
/// `created` / `updated`（毫秒时间戳）。
fn parse_info(value: &Value) -> Option<NativeSessionInfo> {
    let native_id = value.get("id")?.as_str()?.to_string();
    let title = value
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string);
    let directory = value
        .get("directory")
        .and_then(Value::as_str)
        .or_else(|| {
            value
                .get("location")
                .and_then(|location| location.get("directory"))
                .and_then(Value::as_str)
        })
        .map(str::to_string);
    let (created, updated) = match value.get("time") {
        Some(time) => (
            time.get("created").and_then(as_millis),
            time.get("updated").and_then(as_millis),
        ),
        None => (
            value.get("created").and_then(as_millis),
            value.get("updated").and_then(as_millis),
        ),
    };
    Some(NativeSessionInfo {
        native_id,
        title,
        directory,
        created_at: created.and_then(ms_to_iso),
        updated_at: updated.and_then(ms_to_iso),
    })
}

/// 读取毫秒时间戳，兼容整数与浮点数（v2 的 `time` 字段在 OpenAPI 中为 JSON number）。
fn as_millis(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_f64().map(|number| number as i64))
}

fn ms_to_iso(ms: i64) -> Option<String> {
    chrono::DateTime::from_timestamp_millis(ms).map(|value| value.to_rfc3339())
}

/// 会话目录是否与目标项目目录一致（大小写与分隔符不敏感）。
fn directory_matches(working_dir: &str, directory: Option<&str>) -> bool {
    let Some(directory) = directory else {
        return true;
    };
    normalize_path(directory) == normalize_path(working_dir)
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

/// 对查询串 / 路径片段做百分号编码。
fn encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// 一次被记录的请求。
    #[derive(Clone)]
    struct Recorded {
        method: String,
        path: String,
        body: String,
        authorization: Option<String>,
    }

    type Handler =
        Box<dyn Fn(&str, &str, &str) -> (u16, Vec<(String, String)>, String) + Send + Sync>;

    /// 极简 mock HTTP 服务：按处理器返回响应，并记录收到的请求。
    struct MockServer {
        port: u16,
        records: Arc<Mutex<Vec<Recorded>>>,
    }

    impl MockServer {
        fn start<F>(handler: F) -> Self
        where
            F: Fn(&str, &str, &str) -> (u16, Vec<(String, String)>, String) + Send + Sync + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let records = Arc::new(Mutex::new(Vec::new()));
            let sink = records.clone();
            let handler: Arc<Handler> = Arc::new(Box::new(handler));
            thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { continue };
                    let Ok((method, path, body, authorization)) = read_request(&stream) else {
                        continue;
                    };
                    sink.lock().unwrap().push(Recorded {
                        method: method.clone(),
                        path: path.clone(),
                        body: body.clone(),
                        authorization,
                    });
                    let (status, headers, response_body) = handler(&method, &path, &body);
                    let _ = write_response(stream, status, &headers, &response_body);
                }
            });
            MockServer { port, records }
        }

        fn last(&self) -> Recorded {
            self.records
                .lock()
                .unwrap()
                .last()
                .cloned()
                .expect("没有记录到请求")
        }

        fn all(&self) -> Vec<Recorded> {
            self.records.lock().unwrap().clone()
        }
    }

    fn read_request(
        stream: &TcpStream,
    ) -> std::io::Result<(String, String, String, Option<String>)> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let path = parts.next().unwrap_or("").to_string();
        let mut content_length = 0usize;
        let mut authorization = None;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse().unwrap_or(0);
                } else if name.trim().eq_ignore_ascii_case("authorization") {
                    authorization = Some(value.trim().to_string());
                }
            }
        }
        let mut body = vec![0u8; content_length];
        if content_length > 0 {
            reader.read_exact(&mut body)?;
        }
        Ok((
            method,
            path,
            String::from_utf8_lossy(&body).into_owned(),
            authorization,
        ))
    }

    fn write_response(
        mut stream: TcpStream,
        status: u16,
        headers: &[(String, String)],
        body: &str,
    ) -> std::io::Result<()> {
        let reason = match status {
            200 => "OK",
            404 => "Not Found",
            405 => "Method Not Allowed",
            _ => "Status",
        };
        let mut out = format!("HTTP/1.1 {status} {reason}\r\n");
        for (name, value) in headers {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
        out.push_str("Content-Type: application/json\r\n");
        out.push_str(&format!("Content-Length: {}\r\n", body.len()));
        out.push_str("Connection: close\r\n\r\n");
        out.push_str(body);
        stream.write_all(out.as_bytes())?;
        stream.flush()
    }

    fn doc_with(paths: Value) -> String {
        serde_json::json!({ "paths": paths }).to_string()
    }

    fn classic_doc() -> String {
        doc_with(serde_json::json!({
            "/session": { "get": {}, "post": {} },
            "/session/{sessionID}": { "get": {}, "patch": {}, "delete": {} },
        }))
    }

    /// v2 服务的 `GET /api/info` 响应（含 version，v2.0.32 实测字段）。
    fn v2_info() -> String {
        serde_json::json!({
            "version": "2.0.32",
            "pid": 4242,
            "urls": [],
            "paths": { "tmp": "C:\\tmp" },
        })
        .to_string()
    }

    #[test]
    fn create_uses_classic_route_and_query_when_doc_advertises_it() {
        let doc = classic_doc();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            if method == "POST" && path.starts_with("/session?directory=") {
                return (
                    200,
                    vec![],
                    r#"{"id":"ses_classic","title":"标题","directory":"C:\\proj","time":{"created":1,"updated":2}}"#
                        .to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let info = create_at(server.port, None, r"C:\proj", Some("标题")).unwrap();
        assert_eq!(info.native_id, "ses_classic");

        let request = server.last();
        assert_eq!(request.method, "POST");
        assert!(
            request.path.starts_with("/session?directory=C%3A%5Cproj"),
            "经典接口应按查询参数指定目录：{}",
            request.path
        );
        assert!(
            request.body.contains("标题"),
            "标题应写入请求体：{}",
            request.body
        );
    }

    #[test]
    fn create_uses_v2_route_when_only_api_surface_is_advertised() {
        // 该服务的接口文档只提供 v2 接口：此前对 /session 的请求会落到静态处理器并返回 405。
        let doc = doc_with(serde_json::json!({ "/api/session": { "post": {} } }));
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_v2","title":"t","location":{"directory":"C:\\proj"},"time":{"created":1,"updated":2}}}"#
                        .to_string(),
                );
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "nope".to_string(),
            )
        });

        let info = create_at(server.port, None, r"C:\proj", None).unwrap();
        assert_eq!(info.native_id, "ses_v2");
        assert_eq!(info.directory.as_deref(), Some(r"C:\proj"));
        assert_eq!(server.last().path, "/api/session");
    }

    #[test]
    fn create_reports_405_details_without_faking_success() {
        let doc = classic_doc();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                r#"{"message":"Method Not Allowed"}"#.to_string(),
            )
        });

        let error = create_at(server.port, None, r"C:\proj", None).unwrap_err();
        assert_eq!(error.code, "NATIVE_CREATE_FAILED");
        assert!(error.message.contains("405"), "{}", error.message);
        assert!(error.message.contains("POST /session"), "{}", error.message);
        assert!(
            error.message.contains("Method Not Allowed"),
            "应保留服务响应正文：{}",
            error.message
        );
        assert!(
            error.message.contains("Allow"),
            "应保留 Allow 头：{}",
            error.message
        );
    }

    #[test]
    fn create_falls_back_to_classic_when_doc_is_unavailable() {
        let server = MockServer::start(|method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (404, vec![], String::new());
            }
            if method == "POST" && path.starts_with("/session?directory=") {
                return (
                    200,
                    vec![],
                    r#"{"id":"ses_fallback","title":null,"directory":"C:\\proj","time":{"created":1,"updated":2}}"#
                        .to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let info = create_at(server.port, None, r"C:\proj", None).unwrap();
        assert_eq!(info.native_id, "ses_fallback");
    }

    #[test]
    fn create_reports_unsupported_when_doc_lists_no_create_route() {
        let doc = doc_with(serde_json::json!({ "/session": { "get": {} } }));
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            (200, vec![], "{}".to_string())
        });

        let error = create_at(server.port, None, r"C:\proj", None).unwrap_err();
        assert_eq!(error.code, "NATIVE_API_UNSUPPORTED");
    }

    #[test]
    fn get_rename_delete_follow_resolved_classic_base() {
        let doc = classic_doc();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            if method == "GET" && path == "/session/ses_x" {
                return (
                    200,
                    vec![],
                    r#"{"id":"ses_x","title":"t","directory":"C:\\proj","time":{"created":1,"updated":2}}"#
                        .to_string(),
                );
            }
            if method == "PATCH" && path == "/session/ses_x" {
                return (200, vec![], "{}".to_string());
            }
            if method == "DELETE" && path == "/session/ses_x" {
                return (200, vec![], "true".to_string());
            }
            (500, vec![], "unexpected".to_string())
        });

        assert!(get_at(server.port, None, r"C:\proj", "ses_x")
            .unwrap()
            .is_some());
        assert!(rename_at(server.port, None, "ses_x", "新标题").is_ok());
        assert!(delete_at(server.port, None, "ses_x").is_ok());
    }

    #[test]
    fn parses_http_session_shape() {
        let value: Value = serde_json::from_str(
            r#"{"id":"ses_abc","title":"标题","directory":"C:\\proj",
                "time":{"created":1700000000000,"updated":1700000001000}}"#,
        )
        .unwrap();
        let info = parse_info(&value).unwrap();
        assert_eq!(info.native_id, "ses_abc");
        assert_eq!(info.title.as_deref(), Some("标题"));
        assert!(info.created_at.is_some());
        assert!(info.updated_at.is_some());
    }

    #[test]
    fn parses_v2_location_shape() {
        let value: Value = serde_json::from_str(
            r#"{"id":"ses_v2","title":"t","location":{"directory":"C:\\proj"},
                "time":{"created":1700000000000,"updated":1700000002000}}"#,
        )
        .unwrap();
        let info = parse_info(&value).unwrap();
        assert_eq!(info.native_id, "ses_v2");
        assert_eq!(info.directory.as_deref(), Some(r"C:\proj"));
        assert!(info.updated_at.is_some());
    }

    #[test]
    fn parses_cli_list_shape() {
        let value: Value = serde_json::from_str(
            r#"{"id":"ses_x","title":"t","directory":"C:/proj",
                "created":1700000000000,"updated":1700000002000}"#,
        )
        .unwrap();
        let info = parse_info(&value).unwrap();
        assert_eq!(info.native_id, "ses_x");
        assert!(info.updated_at.is_some());
    }

    #[test]
    fn directory_match_ignores_case_and_separators() {
        let ctx_dir = r"C:\Work\Proj";
        assert!(directory_matches(ctx_dir, Some("c:/work/proj")));
        assert!(directory_matches(ctx_dir, Some(r"C:\Work\Proj\")));
        assert!(!directory_matches(ctx_dir, Some(r"C:\Other")));
        assert!(directory_matches(ctx_dir, None));
    }

    #[test]
    fn encodes_query_parameters() {
        assert_eq!(encode_query(r"C:\my project"), "C%3A%5Cmy%20project");
    }

    #[test]
    fn sanitize_detail_collapses_and_limits() {
        assert_eq!(sanitize_detail("a\r\n\tb  c"), "a b c");
        let long = "x".repeat(400);
        assert!(sanitize_detail(&long).chars().count() <= 301);
    }

    // ---- 跨版本兼容回归（OpenCode 1.19.3 与 v2.0.32） ----

    #[test]
    fn classic_preferred_when_v1_doc_lists_both_surfaces() {
        // 1.19.3 同时提供 /session 与 /api/session，但不提供 /api/info；应沿用经典接口。
        let doc = doc_with(serde_json::json!({
            "/session": { "get": {}, "post": {} },
            "/session/{sessionID}": { "get": {}, "patch": {}, "delete": {} },
            "/api/session": { "get": {}, "post": {} },
        }));
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (404, vec![], String::new());
            }
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            if method == "POST" && path.starts_with("/session?directory=") {
                return (
                    200,
                    vec![],
                    r#"{"id":"ses_classic","title":null,"directory":"D:\\test","time":{"created":1,"updated":2}}"#
                        .to_string(),
                );
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "nope".to_string(),
            )
        });

        let info = create_at(server.port, None, r"D:\test", None).unwrap();
        assert_eq!(info.native_id, "ses_classic");
        assert!(
            server
                .last()
                .path
                .starts_with("/session?directory=D%3A%5Ctest"),
            "经典接口应按查询参数传递 Windows 目录：{}",
            server.last().path
        );
    }

    #[test]
    fn create_uses_v2_route_on_v2_server_without_doc() {
        // v2.0.32：不再提供经典 /session 与 /doc，仅有 /api/info 与 /api/session。
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_v2","title":"标题","location":{"directory":"D:\\test"},"time":{"created":1700000000000,"updated":1700000001000}}}"#
                        .to_string(),
                );
            }
            // 经典 /session 在 v2 上已移除，服务落到静态处理器返回 405。
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "Method Not Allowed".to_string(),
            )
        });

        let info = create_at(server.port, None, r"D:\test", Some("标题")).unwrap();
        assert_eq!(info.native_id, "ses_v2");
        assert_eq!(info.directory.as_deref(), Some(r"D:\test"));

        let request = server.last();
        assert_eq!(request.method, "POST");
        assert_eq!(
            request.path, "/api/session",
            "v2 服务必须使用 /api/session，而不是已移除的 /session"
        );
        // 目录经请求体 location.directory 传递，且 JSON 正确转义 Windows 反斜杠。
        let parsed: Value = serde_json::from_str(&request.body).unwrap();
        assert_eq!(
            parsed["location"]["directory"],
            serde_json::json!(r"D:\test")
        );
        assert_eq!(parsed["title"], serde_json::json!("标题"));
    }

    #[test]
    fn create_uses_v2_when_doc_is_not_json_but_server_is_v2() {
        // v2 若对外暴露 HTML 文档，解析失败也不能回退到已移除的经典接口。
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "GET" && path == "/doc" {
                return (200, vec![], "<!doctype html><html></html>".to_string());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_v2","location":{"directory":"D:\\test"},"time":{"created":1,"updated":2}}}"#
                        .to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let info = create_at(server.port, None, r"D:\test", None).unwrap();
        assert_eq!(info.native_id, "ses_v2");
    }

    #[test]
    fn v2_create_405_reports_error_and_does_not_retry() {
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    405,
                    vec![("Allow".to_string(), "GET".to_string())],
                    r#"{"message":"Method Not Allowed"}"#.to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let error = create_at(server.port, None, r"D:\test", None).unwrap_err();
        assert_eq!(error.code, "NATIVE_CREATE_FAILED");
        assert!(
            error.message.contains("POST /api/session"),
            "{}",
            error.message
        );
        assert!(error.message.contains("405"), "{}", error.message);
        // 绝不因 405 切换接口 / 重试，避免产生重复会话。
        let creates = server
            .all()
            .into_iter()
            .filter(|record| record.method == "POST")
            .count();
        assert_eq!(creates, 1, "创建失败后不得重复发起创建请求");
    }

    #[test]
    fn v2_get_rename_delete_use_api_paths() {
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "GET" && path == "/api/session/ses_x" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_x","title":"t","location":{"directory":"C:\\proj"},"time":{"created":1,"updated":2}}}"#
                        .to_string(),
                );
            }
            if method == "PATCH" && path == "/api/session/ses_x" {
                return (204, vec![], String::new());
            }
            if method == "DELETE" && path == "/api/session/ses_x" {
                return (204, vec![], String::new());
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "nope".to_string(),
            )
        });

        assert!(get_at(server.port, None, r"C:\proj", "ses_x")
            .unwrap()
            .is_some());
        assert!(rename_at(server.port, None, "ses_x", "新标题").is_ok());
        assert!(delete_at(server.port, None, "ses_x").is_ok());
    }

    #[test]
    fn create_rejects_response_for_other_directory() {
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_wrong","location":{"directory":"D:\\other"},"time":{"created":1,"updated":2}}}"#
                        .to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let error = create_at(server.port, None, r"D:\test", None).unwrap_err();
        assert_eq!(error.code, "NATIVE_CREATE_FAILED");
        assert!(error.message.contains("D:\\test") || error.message.contains(r"D:\test"));
    }

    #[test]
    fn parses_v2_float_time() {
        let value: Value = serde_json::from_str(
            r#"{"id":"ses_f","title":"t","location":{"directory":"D:\\test"},
                "time":{"created":1700000000000.0,"updated":1700000002000.0}}"#,
        )
        .unwrap();
        let info = parse_info(&value).unwrap();
        assert_eq!(info.native_id, "ses_f");
        assert!(info.created_at.is_some());
        assert!(info.updated_at.is_some());
    }

    // ---- OpenCode v2 HTTP Basic 认证 ----

    #[test]
    fn attaches_basic_authorization_to_api_requests() {
        // v2 需要认证：/api/info 命中后，创建请求必须携带同一 Authorization 头。
        let info_body = v2_info();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (200, vec![], info_body.clone());
            }
            if method == "POST" && path == "/api/session" {
                return (
                    200,
                    vec![],
                    r#"{"data":{"id":"ses_v2","location":{"directory":"D:\\test"},"time":{"created":1,"updated":2}}}"#
                        .to_string(),
                );
            }
            (500, vec![], "unexpected".to_string())
        });

        let authorization = http::basic_authorization("opencode", "secret");
        let info = create_at(server.port, Some(&authorization), r"D:\test", None).unwrap();
        assert_eq!(info.native_id, "ses_v2");

        let recorded = server.all();
        let probe = recorded
            .iter()
            .find(|record| record.path == "/api/info")
            .expect("应探测 /api/info");
        assert_eq!(probe.authorization.as_deref(), Some(authorization.as_str()));
        let create = recorded
            .iter()
            .find(|record| record.path == "/api/session")
            .expect("应创建会话");
        assert_eq!(
            create.authorization.as_deref(),
            Some(authorization.as_str()),
            "创建请求必须携带认证头"
        );
    }

    #[test]
    fn reports_auth_failure_when_v2_rejects_credentials() {
        // v2 服务存在但凭据被拒（401）时，应如实报认证失败，而不是回退经典接口得到 405。
        let server = MockServer::start(|_method, path, _body| {
            if path == "/api/info" {
                return (
                    401,
                    vec![],
                    r#"{"_tag":"UnauthorizedError","message":"Authentication required"}"#
                        .to_string(),
                );
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "nope".to_string(),
            )
        });

        let error = create_at(server.port, None, r"D:\test", None).unwrap_err();
        assert_eq!(error.code, "NATIVE_AUTH_FAILED");
        // 认证失败后不得再对已移除的经典 /session 发起创建请求。
        let creates = server
            .all()
            .into_iter()
            .filter(|record| record.method == "POST")
            .count();
        assert_eq!(creates, 0, "认证失败后不得尝试创建会话");
    }

    #[test]
    fn classic_server_is_unaffected_by_authorization_header() {
        // 经典 1.19.3 无 /api/info（404），忽略 Authorization 头，仍走经典接口。
        let doc = classic_doc();
        let server = MockServer::start(move |method, path, _body| {
            if method == "GET" && path == "/api/info" {
                return (404, vec![], String::new());
            }
            if method == "GET" && path == "/doc" {
                return (200, vec![], doc.clone());
            }
            if method == "POST" && path.starts_with("/session?directory=") {
                return (
                    200,
                    vec![],
                    r#"{"id":"ses_classic","directory":"D:\\test","time":{"created":1,"updated":2}}"#
                        .to_string(),
                );
            }
            (
                405,
                vec![("Allow".to_string(), "GET".to_string())],
                "nope".to_string(),
            )
        });

        let authorization = http::basic_authorization("opencode", "whatever");
        let info = create_at(server.port, Some(&authorization), r"D:\test", None).unwrap();
        assert_eq!(info.native_id, "ses_classic");
    }

    #[test]
    fn http_failure_message_does_not_expose_log_path() {
        let response = http::HttpResponse {
            status: 500,
            headers: vec![("Allow".to_string(), "GET".to_string())],
            body: "{\"error\":\"boom\"}".to_string(),
        };
        let error = http_failure(
            "NATIVE_CREATE_FAILED",
            "创建原生会话",
            "POST",
            "/api/session?directory=secret",
            &response,
        );
        assert!(error.message.contains("已记录诊断日志"));
        let log_path = diagnostics::log_path().to_string_lossy().to_string();
        assert!(
            !error.message.contains(&log_path),
            "错误消息不得暴露日志文件路径：{}",
            error.message
        );
        assert!(!error.message.contains("诊断日志："));
        if let Ok(home) = std::env::var("USERPROFILE") {
            if !home.is_empty() {
                assert!(!error.message.contains(&home), "错误消息不得暴露用户主目录");
            }
        }
    }
}
