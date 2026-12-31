//! AI 工具「原生会话」适配层。
//!
//! 目标：让 VibeAcross 能在**当前项目目录**下，借助各工具**官方公开**的接口
//! 创建真实原生会话、发现历史会话、恢复指定原生会话，同时绝不虚构命令 / 参数。
//!
//! 设计原则：
//!  - 能力必须显式区分「支持 / 不支持 / 尚未核实」，未核实的能力一律不当作支持；
//!  - 只有在工具**真实创建**会话并返回标识后，才写入本地会话记录，且该标识必须来自工具；
//!  - 创建成功但本地保存失败时执行补偿（删除刚创建的原生会话），避免留下孤儿会话；
//!  - 恢复前先确认原生会话仍然存在，缺失时如实报错，绝不静默新建；
//!  - 只读取会话元数据，绝不读取 / 保存任何对话内容。
//!
//! 本模块通过 [`NativeBackend`] 抽象外部交互，测试可注入记录型实现而不真正调用工具。

pub mod claude;
pub mod common;
pub mod cursor;
pub mod diagnostics;
pub mod history;
pub mod http;
pub mod opencode;
pub mod opencode_desktop;
pub mod proc;
pub mod server;
pub mod trae;
pub mod trae_solo;
pub mod workbuddy;

pub use history::{
    HistoryCompleteness, HistoryListing, HistoryQueryState, HistorySource, HistorySourceKind,
};

use crate::error::AppError;
use crate::launch::{self, LaunchGuard, LaunchResult, ProcessLauncher};
use crate::native_claims;
use crate::project_tools;
use crate::projects;
use crate::sessions::{self, Session, SessionStatus};
use crate::tools::detect::Detector;
use crate::tools::service as tools;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 某项原生会话能力的支持程度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Support {
    /// 已在本机核实可用。
    Supported,
    /// 工具本身不提供该能力。
    Unsupported,
    /// 尚未核实，绝不能当作支持。
    NotVerified,
}

/// 一款工具的原生会话能力矩阵。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCapabilities {
    pub tool_id: String,
    pub create: Support,
    pub list: Support,
    pub restore: Support,
    /// 工具是否公开提供可用于定位会话的原生标识。
    pub native_id: Support,
    pub rename_title: Support,
    /// 是否可删除指定的原生会话（不是清空整个会话存储）。
    pub delete: Support,
    /// 历史会话的数据来源与限制（结构化，供界面如实展示）。
    pub history: HistorySource,
    /// 能力的核实依据与已知限制（面向用户如实说明）。
    pub notes: String,
}

/// 一条原生会话的公开信息（不含任何对话内容）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSessionInfo {
    pub native_id: String,
    pub title: Option<String>,
    pub directory: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// 执行原生会话操作所需的工具上下文。
#[derive(Debug, Clone)]
pub struct ToolContext {
    /// 内置工具标识（如 "opencode"），用于能力判定与适配器分发。
    pub tool_id: String,
    pub tool_name: String,
    pub executable: PathBuf,
    /// 会话所属项目目录。
    pub working_dir: PathBuf,
}

/// 返回某款内置工具的原生会话能力矩阵。
///
/// 依据：OpenCode 1.19.0 与 Claude Code 2.1.301 均在本机核实过公开接口；
/// 桌面类工具未提供会话接口；未安装 / 未核实的工具一律标记为「尚未核实」。
pub fn capabilities_for(tool_id: &str) -> SessionCapabilities {
    let (create, list, restore, native_id, rename_title, delete, notes) = match tool_id {
        "opencode" => (
            Support::Supported,
            Support::Supported,
            Support::Supported,
            Support::Supported,
            Support::Supported,
            Support::Supported,
            "已在 OpenCode 1.19.0 本机核实：经官方 HTTP 服务（opencode serve）创建 / 查询 / 删除会话与修改标题，经 `session list --format json` 枚举历史，经 `--session <id>` 恢复。会话接口依据服务自带的 OpenAPI 文档（`/doc`）在经典接口（`/session`）与 v2 接口（`/api/session`）之间据实选择，以兼容不同版本 / 连接模式；删除会话仅删除指定会话，不触碰其它会话。",
        ),
        "claude-code" => (
            Support::Supported,
            Support::Supported,
            Support::Supported,
            Support::Supported,
            Support::Unsupported,
            Support::Unsupported,
            "已在 Claude Code 2.1.301 本机端到端核实：以 `claude --session-id <uuid>` 绑定调用方生成的原生标识开新会话，以 `claude --resume <id>` 恢复既有会话（经 `-p --output-format json` 确认 session_id 一致）。历史会话枚举基于官方公开的本地转录目录（`~/.claude/projects/`，可由 `CLAUDE_CONFIG_DIR` 覆盖），每个会话一个 JSONL 文件；仅读取其元数据（sessionId / cwd / summary / timestamp），据权威的 `cwd` 字段归属项目，不解析任何消息内容。官方仍未提供对既有会话的命令行改名（`-n` 仅创建时可用）与删除接口，因此不启用标题同步与原生删除。",
        ),
        "cursor" => (
            Support::Unsupported,
            Support::Supported,
            Support::Unsupported,
            Support::Supported,
            Support::Unsupported,
            Support::Unsupported,
            "Cursor 为桌面编辑器，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。历史会话以只读方式来自 Cursor 本地落盘的转录目录（`~/.cursor/projects/<工作区编码>/agent-transcripts/<会话id>/<会话id>.jsonl`），据目录编码正向归属当前项目，标题优先取转录中首条有效用户消息（清理截断），否则回退「会话 <短ID>」。不读写完整对话正文，也不写入任何记录。",
        ),
        "trae" => (
            Support::Unsupported,
            Support::Supported,
            Support::Unsupported,
            Support::Supported,
            Support::Unsupported,
            Support::Unsupported,
            "Trae 为桌面 IDE，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。历史会话以只读方式来自 Trae CN 的本地会话记忆（`~/.trae-cn/memory/projects/<项目编码>/<日期>/session_memory_<会话id>.jsonl`，同一会话的多个日期快照会去重取最新），标题取记忆中的 `intent`。注意：该来源为会话记忆摘要而非完整转录，据此无法恢复会话。",
        ),
        "trae-solo" => (
            Support::Unsupported,
            Support::Unsupported,
            Support::Unsupported,
            Support::Unsupported,
            Support::Unsupported,
            Support::Unsupported,
            "TRAE SOLO 为独立于 Trae IDE 的桌面应用，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。其本地会话数据库（`%APPDATA%\\TRAE SOLO CN\\ModularData\\ai-agent\\database.db`）为加密格式，无法以只读方式解析，因此不提供历史会话枚举，也不读取其中任何数据。",
        ),
            "workbuddy" => (
                Support::Unsupported,
                Support::Supported,
                Support::Unsupported,
                Support::Supported,
                Support::Unsupported,
                Support::Unsupported,
                "WorkBuddy 为桌面应用，未提供创建 / 恢复 / 改名 / 删除会话的接口；仅支持以项目目录启动。历史会话以只读方式来自其本地数据库 `~/.workbuddy/workbuddy.db` 的 `sessions` 表，按 `cwd` 字段归属当前项目，标题取 `custom_title` / `title`，时间取 `created_at` / `updated_at`；`~/.workbuddy/sessions/<pid>.json` 仅为运行中的守护进程状态，不作为会话历史。数据库全程只读，不修改 / 迁移 / 删除原始数据。",
            ),
            "opencode-desktop" => (
                Support::Unsupported,
                Support::Supported,
                Support::Unsupported,
                Support::Supported,
                Support::Unsupported,
                Support::Unsupported,
                "OpenCode 桌面应用是图形界面外壳，内部运行与 `opencode` 命令行工具相同的 OpenCode 服务内核，并共用同一份本地会话存储（`%USERPROFILE%\\.local\\share\\opencode\\opencode.db`，SQLite；会话表 `session`）。因此其历史会话与命令行工具同源：以只读方式直接查询该数据库，据 `directory` 字段归属当前项目、排除已归档会话，标题取自 `title`。桌面应用内嵌的本地服务仅监听随机回环端口并使用每次启动随机生成的密码（Basic 认证、来源限于应用自身），外部进程无法连接；其可执行文件为图形程序，不能作为无头服务启动。故不提供创建 / 恢复 / 改名 / 删除能力，也不写入任何数据。",
            ),
            _ => (
            Support::NotVerified,
            Support::NotVerified,
            Support::NotVerified,
            Support::NotVerified,
            Support::NotVerified,
            Support::NotVerified,
            "尚未核实该工具是否提供原生会话接口，暂不启用相关操作。",
        ),
    };
    SessionCapabilities {
        tool_id: tool_id.to_string(),
        create,
        list,
        restore,
        native_id,
        rename_title,
        delete,
        history: HistorySource::for_tool(tool_id),
        notes: notes.to_string(),
    }
}

/// 原生会话后端：按工具分发到具体适配器。测试注入假实现。
pub trait NativeBackend: Send + Sync {
    fn capabilities(&self, tool_id: &str) -> SessionCapabilities;
    fn create(&self, ctx: &ToolContext, title: Option<&str>)
        -> Result<NativeSessionInfo, AppError>;
    fn list(&self, ctx: &ToolContext) -> Result<Vec<NativeSessionInfo>, AppError>;
    /// 带数据源状态的枚举。默认实现把 `list` 的结果视为「数据源可用」，
    /// 供测试替身使用；真实后端按工具区分来源缺失 / 无法读取 / 结构不受支持。
    fn list_with_state(&self, ctx: &ToolContext) -> Result<HistoryListing, AppError> {
        Ok(HistoryListing::available(self.list(ctx)?))
    }
    fn get(&self, ctx: &ToolContext, native_id: &str) -> Result<Option<NativeSessionInfo>, AppError>;
    fn rename_title(&self, ctx: &ToolContext, native_id: &str, title: &str) -> Result<(), AppError>;
    /// 删除指定的原生会话（绝不删除整个会话存储或项目目录）。
    ///
    /// 既用于「创建失败但未能保存关联」的补偿回滚，也用于用户确认后的会话删除；
    /// 目标必须由调用方依据本地记录解析出真实原生标识后传入，绝不猜测。
    fn delete(&self, ctx: &ToolContext, native_id: &str) -> Result<(), AppError>;

    /// 恢复前是否具备可靠的原生会话存在性查询能力。
    ///
    /// 为 false 时不进行预检，缺失判定完全交给工具自身（绝不静默新建）。
    fn can_verify_exists(&self, tool_id: &str) -> bool;

    /// 创建后首次进入新会话所需的启动参数（不含可执行文件本身）。
    fn create_launch_args(
        &self,
        ctx: &ToolContext,
        native_id: &str,
    ) -> Result<Vec<String>, AppError>;

    /// 恢复既有原生会话所需的启动参数（不含可执行文件本身）。
    fn restore_launch_args(
        &self,
        ctx: &ToolContext,
        native_id: &str,
    ) -> Result<Vec<String>, AppError>;
}

/// 使用真实工具进程 / HTTP 服务的后端实现。
#[derive(Debug, Default)]
pub struct SystemNativeBackend;

impl SystemNativeBackend {
    pub fn new() -> Self {
        Self
    }
}

impl NativeBackend for SystemNativeBackend {
    fn capabilities(&self, tool_id: &str) -> SessionCapabilities {
        capabilities_for(tool_id)
    }

    fn create(
        &self,
        ctx: &ToolContext,
        title: Option<&str>,
    ) -> Result<NativeSessionInfo, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::create(ctx, title),
            "claude-code" => claude::create(ctx, title),
            _ => Err(unsupported_capability("创建")),
        }
    }

    fn list(&self, ctx: &ToolContext) -> Result<Vec<NativeSessionInfo>, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::list(ctx),
            "opencode-desktop" => opencode_desktop::list(ctx),
            "claude-code" => claude::list(ctx),
            "cursor" => cursor::list(ctx),
            "trae" => trae::list(ctx),
            "trae-solo" => trae_solo::list(ctx),
            "workbuddy" => workbuddy::list(ctx),
            _ => Err(unsupported_capability("枚举")),
        }
    }

    fn list_with_state(&self, ctx: &ToolContext) -> Result<HistoryListing, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::list_with_state(ctx),
            "opencode-desktop" => opencode_desktop::list_with_state(ctx),
            "claude-code" => claude::list_with_state(ctx),
            "cursor" => cursor::list_with_state(ctx),
            "trae" => trae::list_with_state(ctx),
            "trae-solo" => trae_solo::list_with_state(ctx),
            "workbuddy" => workbuddy::list_with_state(ctx),
            _ => Err(unsupported_capability("枚举")),
        }
    }

    fn get(&self, ctx: &ToolContext, native_id: &str) -> Result<Option<NativeSessionInfo>, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::get(ctx, native_id),
            _ => Err(unsupported_capability("查询")),
        }
    }

    fn rename_title(&self, ctx: &ToolContext, native_id: &str, title: &str) -> Result<(), AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::rename_title(ctx, native_id, title),
            _ => Err(unsupported_capability("修改标题")),
        }
    }

    fn delete(&self, ctx: &ToolContext, native_id: &str) -> Result<(), AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => opencode::delete(ctx, native_id),
            _ => Err(unsupported_capability("删除")),
        }
    }

    fn can_verify_exists(&self, tool_id: &str) -> bool {
        matches!(tool_id, "opencode")
    }

    fn create_launch_args(
        &self,
        ctx: &ToolContext,
        native_id: &str,
    ) -> Result<Vec<String>, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => Ok(opencode::create_launch_args(native_id)),
            "claude-code" => Ok(claude::create_launch_args(native_id)),
            _ => Err(unsupported_capability("创建")),
        }
    }

    fn restore_launch_args(
        &self,
        ctx: &ToolContext,
        native_id: &str,
    ) -> Result<Vec<String>, AppError> {
        match ctx.tool_id.as_str() {
            "opencode" => Ok(opencode::restore_launch_args(native_id)),
            "claude-code" => Ok(claude::restore_launch_args(native_id)),
            _ => Err(unsupported_capability("恢复")),
        }
    }
}

fn unsupported_capability(action: &str) -> AppError {
    AppError::new(
        "NATIVE_CAPABILITY_UNSUPPORTED",
        format!("当前工具不支持「{action}」原生会话操作。"),
    )
}

/// 构建工具上下文：校验项目目录存在、工具安装有效并取得可执行文件路径。
///
/// 在创建 / 枚举 / 恢复原生会话之前先确认项目目录存在且可访问，避免在无效目录下
/// 创建出无法追踪或指向错误位置的会话。
pub fn tool_context(
    conn: &Connection,
    _detector: &dyn Detector,
    tool_install_id: &str,
    working_dir: &Path,
) -> Result<ToolContext, AppError> {
    let metadata = std::fs::metadata(working_dir).map_err(|_| {
        AppError::new(
            "PROJECT_PATH_MISSING",
            format!("项目目录不存在或不可访问：{}", working_dir.display()),
        )
    })?;
    if !metadata.is_dir() {
        return Err(AppError::new(
            "PROJECT_PATH_NOT_DIR",
            format!("项目路径不是目录：{}", working_dir.display()),
        ));
    }

    let state = tools::tool_state(conn)?;
    let entry = state
        .entries
        .iter()
        .find(|entry| entry.id == tool_install_id)
        .ok_or_else(|| AppError::new("TOOL_NOT_FOUND", "未找到该开发工具配置，请重新选择。"))?;
    if !entry.installed {
        return Err(AppError::new("TOOL_NOT_READY", entry.launch.reason.clone()));
    }
    let executable = entry
        .executable_path
        .clone()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::new("TOOL_CONFIG_REQUIRED", "该工具缺少可执行文件路径。"))?;
    Ok(ToolContext {
        tool_id: entry.tool_id.clone(),
        tool_name: entry.name.clone(),
        executable: PathBuf::from(executable),
        working_dir: working_dir.to_path_buf(),
    })
}

/// 创建原生会话的输入。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeCreateInput {
    pub project_id: String,
    /// 工具安装 id（`tool_installations.id`）。
    pub tool_id: String,
    /// 显示名称 / 原生标题；为空时由工具自动生成。
    #[serde(default)]
    pub display_name: Option<String>,
    /// 创建成功后是否立即在工具中打开（默认 true）。
    #[serde(default = "default_true")]
    pub launch: bool,
}

fn default_true() -> bool {
    true
}

/// 创建原生会话的结果。会话记录已保存，但启动可能单独失败（如实报告）。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeCreateOutcome {
    pub session: Session,
    pub native: NativeSessionInfo,
    pub launch: Option<LaunchResult>,
    pub launch_error: Option<AppError>,
}

/// 重命名结果：是否同时修改了原生标题。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameOutcome {
    pub session: Session,
    pub native_renamed: bool,
}

fn short_id(id: &str) -> String {
    id.chars().rev().take(6).collect::<String>().chars().rev().collect()
}

/// 创建原生会话的锁内准备结果。
pub struct CreatePlan {
    pub project_id: String,
    pub tool_id: String,
    pub ctx: ToolContext,
    pub display_name: Option<String>,
    pub launch: bool,
}

/// 创建准备（锁内）：校验项目、工具上下文并整理标题；不调用工具适配器。
pub fn prepare_create(
    conn: &Connection,
    detector: &dyn Detector,
    input: &NativeCreateInput,
) -> Result<CreatePlan, AppError> {
    let project = projects::get_project(conn, &input.project_id)?;
    let working_dir = PathBuf::from(&project.path);
    let ctx = tool_context(conn, detector, &input.tool_id, &working_dir)?;
    let display_name = input
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    Ok(CreatePlan {
        project_id: project.id,
        tool_id: input.tool_id.clone(),
        ctx,
        display_name,
        launch: input.launch,
    })
}

/// 创建执行（无锁）：检查创建能力并调用工具创建真实原生会话。
pub fn execute_create(
    plan: &CreatePlan,
    backend: &dyn NativeBackend,
) -> Result<NativeSessionInfo, AppError> {
    let caps = backend.capabilities(&plan.ctx.tool_id);
    match caps.create {
        Support::Supported => {}
        Support::Unsupported => {
            return Err(AppError::new(
                "NATIVE_CREATE_UNSUPPORTED",
                format!("{} 不支持创建原生会话。", plan.ctx.tool_name),
            ))
        }
        Support::NotVerified => {
            return Err(AppError::new(
                "NATIVE_CREATE_NOT_VERIFIED",
                format!(
                    "尚未核实 {} 的原生会话创建能力，已取消操作以免产生无法追踪的会话。",
                    plan.ctx.tool_name
                ),
            ))
        }
    }
    backend.create(&plan.ctx, plan.display_name.as_deref())
}

/// 创建写回（锁内）：建立项目 × 工具关联并写入本地会话记录（含归属事务）。
///
/// 失败时由调用方在锁外调用 [`compensate_created`] 删除刚创建的原生会话。
pub fn persist_created(
    conn: &Connection,
    plan: &CreatePlan,
    native: &NativeSessionInfo,
) -> Result<Session, AppError> {
    let association = project_tools::ensure(conn, &plan.project_id, &plan.tool_id)?;
    let local_name = plan
        .display_name
        .clone()
        .or_else(|| native.title.clone())
        .unwrap_or_else(|| format!("会话 {}", short_id(&native.native_id)));
    sessions::insert_native(conn, &association.id, &local_name, &native.native_id, None)
}

/// 创建补偿（无锁）：删除刚创建但未能保存关联的原生会话（忽略失败，避免留下孤儿）。
pub fn compensate_created(plan: &CreatePlan, backend: &dyn NativeBackend, native_id: &str) {
    let _ = backend.delete(&plan.ctx, native_id);
}

/// 保存关联失败时的统一错误（保持既有错误码与提示语）。
pub fn persist_failure(native: &NativeSessionInfo, error: &AppError) -> AppError {
    AppError::new(
        "NATIVE_SESSION_PERSIST_FAILED",
        format!(
            "原生会话已创建（标识 {}），但保存关联失败，已尝试回滚：{}",
            native.native_id, error.message
        ),
    )
}

/// 创建原生会话并在成功后写入本地记录；若保存失败则回滚刚创建的原生会话。
///
/// 同一连接上的三段式包装；需要锁外调用工具时由命令层分三次获取连接后分别调用
/// `prepare_create` / `execute_create` / `persist_created`。
pub fn create(
    conn: &Connection,
    backend: &dyn NativeBackend,
    launcher: &dyn ProcessLauncher,
    guard: &LaunchGuard,
    detector: &dyn Detector,
    input: NativeCreateInput,
) -> Result<NativeCreateOutcome, AppError> {
    let plan = prepare_create(conn, detector, &input)?;
    let native = execute_create(&plan, backend)?;

    let session = match persist_created(conn, &plan, &native) {
        Ok(session) => session,
        Err(error) => {
            // 补偿：删除刚刚创建但未能保存关联的原生会话，避免留下孤儿会话。
            compensate_created(&plan, backend, &native.native_id);
            return Err(persist_failure(&native, &error));
        }
    };

    let (launch_result, launch_error) = if plan.launch {
        match backend
            .create_launch_args(&plan.ctx, &native.native_id)
            .and_then(|args| {
                launch::launch_with_args(
                    conn,
                    launcher,
                    guard,
                    &plan.project_id,
                    Some(&plan.tool_id),
                    &args,
                    detector,
                )
            }) {
            Ok(result) => {
                let _ = sessions::touch(conn, &session.id);
                (Some(result), None)
            }
            Err(error) => (None, Some(error)),
        }
    } else {
        (None, None)
    };

    Ok(NativeCreateOutcome {
        session,
        native,
        launch: launch_result,
        launch_error,
    })
}

/// 枚举当前项目目录下的原生会话（只读，不写入任何记录）。
pub fn list_native(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    project_id: &str,
    tool_install_id: &str,
) -> Result<Vec<NativeSessionInfo>, AppError> {
    Ok(list_native_with_state(conn, backend, detector, project_id, tool_install_id)?.items)
}

/// 原生会话枚举 / 同步的锁内准备结果：已校验项目与工具上下文，不访问工具数据源。
pub struct NativeListPlan {
    pub project_id: String,
    pub tool_install_id: String,
    pub ctx: ToolContext,
}

/// 枚举准备（锁内）：只做数据库读取与目录 / 工具校验，不调用工具适配器。
pub fn prepare_list(
    conn: &Connection,
    detector: &dyn Detector,
    project_id: &str,
    tool_install_id: &str,
) -> Result<NativeListPlan, AppError> {
    let project = projects::get_project(conn, project_id)?;
    let ctx = tool_context(conn, detector, tool_install_id, Path::new(&project.path))?;
    Ok(NativeListPlan {
        project_id: project.id,
        tool_install_id: tool_install_id.to_string(),
        ctx,
    })
}

/// 枚举执行（无锁）：检查列表能力并读取工具的原生会话数据源。
pub fn execute_list(
    plan: &NativeListPlan,
    backend: &dyn NativeBackend,
) -> Result<HistoryListing, AppError> {
    if backend.capabilities(&plan.ctx.tool_id).list != Support::Supported {
        return Err(AppError::new(
            "NATIVE_LIST_UNSUPPORTED",
            format!("{} 不支持枚举原生会话。", plan.ctx.tool_name),
        ));
    }
    backend.list_with_state(&plan.ctx)
}

/// 带数据源状态的枚举：区分「有历史 / 没有历史 / 来源不存在 / 无法读取 / 结构不受支持」。
///
/// 能力不支持的工具仍如实报错（`NATIVE_LIST_UNSUPPORTED`），绝不声称查询成功。
pub fn list_native_with_state(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    project_id: &str,
    tool_install_id: &str,
) -> Result<HistoryListing, AppError> {
    let plan = prepare_list(conn, detector, project_id, tool_install_id)?;
    execute_list(&plan, backend)
}

/// 同步后的结果：本地会话列表 + 本次查询的数据源状态。
///
/// `state` 与 `sessions` 相互独立：来源不存在 / 无法读取时 `sessions` 为空，
/// 但状态如实反映原因，界面据此区分「没有历史」与「读取失败」。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub state: HistoryQueryState,
    pub sessions: Vec<Session>,
    /// 因「已归属于其它项目身份（含已被移除的项目）」而被跳过的原生会话数量。
    /// 这些会话仍保留在工具中，只是不会自动归入当前项目。
    pub skipped: usize,
}

/// 将工具中的原生会话导入（幂等）为本地会话记录，并返回数据源状态与同步后的本地列表。
///
/// 归属规则：一条原生会话一旦被某个项目身份认领（见 [`crate::native_claims`]），
/// 就只属于该项目身份。因此，当某个项目被移除后，即使在同一路径重建一个同名项目，
/// 旧项目遗留的原生会话也不会被自动重新归入新项目；这些会话计入 `skipped` 如实返回，
/// 绝不静默改投新项目。
/// 同步准备（锁内）：同 [`prepare_list`]，不访问工具数据源。
pub fn prepare_sync(
    conn: &Connection,
    detector: &dyn Detector,
    project_id: &str,
    tool_install_id: &str,
) -> Result<NativeListPlan, AppError> {
    prepare_list(conn, detector, project_id, tool_install_id)
}

/// 同步执行（无锁）：从工具数据源读取原生会话列表。
pub fn execute_sync(
    plan: &NativeListPlan,
    backend: &dyn NativeBackend,
) -> Result<HistoryListing, AppError> {
    execute_list(plan, backend)
}

/// 同步写回（锁内）：单事务批量写入会话与归属，提交后一次取回结果。
///
/// 归属判定、既有记录判定与写入在同一个事务快照内完成：先批量预取
/// （claims 归属 / 已有会话标识），再循环内只做内存判断与单事务写入。
pub fn commit_sync(
    conn: &Connection,
    plan: &NativeListPlan,
    listing: HistoryListing,
) -> Result<SyncOutcome, AppError> {
    let association = project_tools::ensure(conn, &plan.project_id, &plan.tool_install_id)?;

    let tx = conn.unchecked_transaction()?;
    let identity = native_claims::association_identity(&tx, &association.id)?;
    let claim_tool_id = identity.as_ref().map(|(tool_id, _)| tool_id.clone());
    let mut owners = match claim_tool_id.as_deref() {
        Some(tool_id) => native_claims::owners_for_tool(&tx, tool_id)?,
        None => std::collections::HashMap::new(),
    };
    let mut existing_ids = sessions::existing_native_ids(&tx, &association.id)?;
    let mut pending_claims: Vec<String> = Vec::new();
    let mut included_ids: Vec<String> = Vec::with_capacity(listing.items.len());
    let mut skipped = 0usize;

    for native in &listing.items {
        // 已被其它项目身份（含已移除项目）认领的原生会话不写入、不改投当前项目。
        if matches!(
            owners.get(&native.native_id),
            Some(owner) if owner != &plan.project_id
        ) {
            skipped += 1;
            continue;
        }
        if !existing_ids.contains(&native.native_id) {
            let name = native
                .title
                .clone()
                .unwrap_or_else(|| format!("会话 {}", short_id(&native.native_id)));
            sessions::insert_native_in_tx(&tx, &association.id, &name, &native.native_id, None)?;
            existing_ids.insert(native.native_id.clone());
        }
        // 归属登记（幂等）：仅对尚未登记的会话插入，已属于本项目或其它身份的保持不变。
        // 既有本地记录即使归属登记未归本项目也不改动记录本身，与 upsert_native 语义一致。
        if claim_tool_id.is_some() && !owners.contains_key(&native.native_id) {
            owners.insert(native.native_id.clone(), plan.project_id.clone());
            pending_claims.push(native.native_id.clone());
        }
        included_ids.push(native.native_id.clone());
    }

    if let Some(tool_id) = claim_tool_id.as_deref() {
        native_claims::claim_many(&tx, tool_id, &plan.project_id, &pending_claims)?;
    }
    tx.commit()?;

    // 事务提交后一次性取回该关联下的会话（路径状态按去重路径批量回填），按枚举顺序组装结果。
    let all = sessions::list_for_association(conn, &association.id)?;
    let by_native: std::collections::HashMap<String, Session> = all
        .into_iter()
        .filter_map(|session| {
            let native_id = session.native_session_id.clone()?;
            Some((native_id, session))
        })
        .collect();
    let sessions_out: Vec<Session> = included_ids
        .iter()
        .filter_map(|native_id| by_native.get(native_id).cloned())
        .collect();

    Ok(SyncOutcome {
        state: listing.state,
        sessions: sessions_out,
        skipped,
    })
}

/// 将工具中的原生会话导入（幂等）为本地会话记录，并返回数据源状态与同步后的本地列表。
///
/// 归属规则：一条原生会话一旦被某个项目身份认领（见 [`crate::native_claims`]），
/// 就只属于该项目身份。因此，当某个项目被移除后，即使在同一路径重建一个同名项目，
/// 旧项目遗留的原生会话也不会被自动重新归入新项目；这些会话计入 `skipped` 如实返回，
/// 绝不静默改投新项目。
///
/// 同一连接上的三段式包装；需要锁外枚举时由调用方分三次获取连接后分别调用
/// [`prepare_sync`] / [`execute_sync`] / [`commit_sync`]。
pub fn sync(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    project_id: &str,
    tool_install_id: &str,
) -> Result<SyncOutcome, AppError> {
    let plan = prepare_sync(conn, detector, project_id, tool_install_id)?;
    let listing = execute_sync(&plan, backend)?;
    commit_sync(conn, &plan, listing)
}

/// 恢复原生会话的锁内准备结果。
pub struct RestorePlan {
    pub session_id: String,
    pub project_id: String,
    pub tool_id: String,
    pub native_id: String,
    pub ctx: ToolContext,
}

/// 恢复准备（锁内）：校验会话状态、原生标识、项目与工具上下文；不访问工具数据源。
pub fn prepare_restore(
    conn: &Connection,
    detector: &dyn Detector,
    session_id: &str,
) -> Result<RestorePlan, AppError> {
    let session = sessions::get(conn, session_id)?;
    if session.status == SessionStatus::NativeDeleted {
        return Err(AppError::new(
            "NATIVE_SESSION_DELETED",
            "该会话对应的原生会话已被删除，无法恢复；可清理本地记录或改用「打开项目」。",
        ));
    }
    let native_id = session.native_session_id.clone().ok_or_else(|| {
        AppError::new(
            "SESSION_NO_NATIVE_ID",
            "该会话没有原生会话标识，无法恢复原生会话；可改用「打开项目」在工具中继续。",
        )
    })?;
    let project = projects::get_project(conn, &session.project_id)?;
    let ctx = tool_context(conn, detector, &session.tool_id, Path::new(&project.path))?;
    Ok(RestorePlan {
        session_id: session.id,
        project_id: session.project_id,
        tool_id: session.tool_id,
        native_id,
        ctx,
    })
}

/// 恢复执行（无锁）：检查恢复能力、预检原生会话存在性，并构造受控恢复参数。
pub fn execute_restore(
    plan: &RestorePlan,
    backend: &dyn NativeBackend,
) -> Result<Vec<String>, AppError> {
    if backend.capabilities(&plan.ctx.tool_id).restore != Support::Supported {
        return Err(AppError::new(
            "NATIVE_RESTORE_UNSUPPORTED",
            format!("{} 不支持恢复指定原生会话。", plan.ctx.tool_name),
        ));
    }

    // 仅在工具具备可靠的存在性查询能力时才预检；否则把缺失判定交给工具自身。
    if backend.can_verify_exists(&plan.ctx.tool_id) {
        match backend.get(&plan.ctx, &plan.native_id)? {
            Some(_) => {}
            None => {
                return Err(AppError::new(
                    "NATIVE_SESSION_MISSING",
                    "对应的原生会话已不存在，请刷新历史会话列表。",
                ))
            }
        }
    }

    backend.restore_launch_args(&plan.ctx, &plan.native_id)
}

/// 恢复写回（锁内）：会话仍存在才更新最近使用时间；已被删除时不报错，
/// 在结果上标注 `SESSION_GONE`（保留已创建的进程结果）。
pub fn record_restore_use(
    conn: &Connection,
    session_id: &str,
    result: &mut LaunchResult,
) -> Result<(), AppError> {
    if sessions::exists(conn, session_id)? {
        let _ = sessions::touch(conn, session_id);
    } else if result.warning.is_none() {
        result.warning = Some(launch::WARNING_SESSION_GONE.to_string());
    }
    Ok(())
}

/// 恢复本地记录所对应的原生会话；先确认其仍存在，绝不静默新建。
///
/// 同一连接上的三段式包装；需要锁外访问工具时由命令层分阶段调用。
pub fn restore(
    conn: &Connection,
    backend: &dyn NativeBackend,
    launcher: &dyn ProcessLauncher,
    guard: &LaunchGuard,
    detector: &dyn Detector,
    session_id: &str,
) -> Result<LaunchResult, AppError> {
    let plan = prepare_restore(conn, detector, session_id)?;
    let args = execute_restore(&plan, backend)?;
    let mut result = launch::launch_with_args(
        conn,
        launcher,
        guard,
        &plan.project_id,
        Some(&plan.tool_id),
        &args,
        detector,
    )?;
    record_restore_use(conn, &plan.session_id, &mut result)?;
    Ok(result)
}

/// 重命名会话的锁内准备结果。
pub struct RenamePlan {
    pub session_id: String,
    pub display_name: String,
    pub baseline_updated_at: String,
    pub sync_native: bool,
    pub native_id: Option<String>,
    pub ctx: Option<ToolContext>,
}

/// 重命名准备（锁内）：校验本地名称、会话状态与原生上下文；不访问工具数据源。
pub fn prepare_rename(
    conn: &Connection,
    detector: &dyn Detector,
    session_id: &str,
    display_name_raw: &str,
    sync_native: bool,
) -> Result<RenamePlan, AppError> {
    let session = sessions::get(conn, session_id)?;
    // 先校验名称，避免原生标题已改而本地名称非法。
    let display_name = sessions::validate_display_name(display_name_raw)?;
    let mut plan = RenamePlan {
        session_id: session.id.clone(),
        display_name,
        baseline_updated_at: session.updated_at.clone(),
        sync_native,
        native_id: None,
        ctx: None,
    };
    if sync_native {
        if session.status == SessionStatus::NativeDeleted {
            return Err(AppError::new(
                "NATIVE_SESSION_DELETED",
                "该会话对应的原生会话已被删除，无法同步修改原生标题；可仅修改本地显示名称。",
            ));
        }
        let native_id = session.native_session_id.clone().ok_or_else(|| {
            AppError::new(
                "SESSION_NO_NATIVE_ID",
                "该会话没有原生会话标识，无法同步修改原生标题。",
            )
        })?;
        let project = projects::get_project(conn, &session.project_id)?;
        let ctx = tool_context(conn, detector, &session.tool_id, Path::new(&project.path))?;
        plan.native_id = Some(native_id);
        plan.ctx = Some(ctx);
    }
    Ok(plan)
}

/// 重命名执行（无锁）：必要时先修改工具中的原生标题，返回是否已改原生。
pub fn execute_rename(
    plan: &RenamePlan,
    backend: &dyn NativeBackend,
) -> Result<bool, AppError> {
    if !plan.sync_native {
        return Ok(false);
    }
    let ctx = plan
        .ctx
        .as_ref()
        .ok_or_else(|| AppError::new("NATIVE_RENAME_UNSUPPORTED", "缺少原生会话上下文。"))?;
    let native_id = plan
        .native_id
        .as_deref()
        .ok_or_else(|| AppError::new("NATIVE_RENAME_UNSUPPORTED", "缺少原生会话标识。"))?;
    if backend.capabilities(&ctx.tool_id).rename_title != Support::Supported {
        return Err(AppError::new(
            "NATIVE_RENAME_UNSUPPORTED",
            format!(
                "{} 不支持修改原生会话标题，仅可修改本地显示名称。",
                ctx.tool_name
            ),
        ));
    }
    backend.rename_title(ctx, native_id, &plan.display_name)?;
    Ok(true)
}

fn rename_conflict(plan: &RenamePlan, native_renamed: bool) -> AppError {
    let message = if native_renamed {
        "会话在操作期间已被其它操作修改，本地显示名称未覆盖；工具中的原生标题已修改。"
    } else {
        "会话在操作期间已被其它操作修改，本地显示名称未覆盖，请刷新后重试。"
    };
    AppError::new("CONFLICT_STALE", message).with_details(serde_json::json!({
        "resource": "session",
        "id": plan.session_id,
        "nativeRenamed": native_renamed,
    }))
}

/// 重命名写回（锁内）：重新读取会话并比对 `updated_at` 基线。
///
/// 本地行已变化（或已被删除）时不覆盖，返回 `CONFLICT_STALE`（details 中带
/// `nativeRenamed` 如实说明原生标题是否已改）。
pub fn commit_rename(
    conn: &Connection,
    plan: &RenamePlan,
    native_renamed: bool,
) -> Result<RenameOutcome, AppError> {
    let current = match sessions::get(conn, &plan.session_id) {
        Ok(current) => current,
        Err(error) if error.code == "SESSION_NOT_FOUND" => {
            return Err(rename_conflict(plan, native_renamed))
        }
        Err(error) => return Err(error),
    };
    if current.updated_at != plan.baseline_updated_at {
        return Err(rename_conflict(plan, native_renamed));
    }
    let updated = sessions::rename(conn, &plan.session_id, &plan.display_name)?;
    Ok(RenameOutcome {
        session: updated,
        native_renamed,
    })
}

/// 重命名会话：始终修改本地显示名；`sync_native` 为真时同时尝试修改原生标题。
///
/// 若工具不支持修改原生标题，则**不**进行本地重命名并如实报错，避免用户误以为
/// 原生标题已同步。
///
/// 同一连接上的三段式包装；需要锁外调用工具时由命令层分阶段调用。
pub fn rename(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    session_id: &str,
    display_name: &str,
    sync_native: bool,
) -> Result<RenameOutcome, AppError> {
    let plan = prepare_rename(conn, detector, session_id, display_name, sync_native)?;
    let native_renamed = execute_rename(&plan, backend)?;
    commit_rename(conn, &plan, native_renamed)
}

/// 删除范围：明确决定删除 VibeAcross 本地记录、AI 工具中的原生会话，或两者。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeleteScope {
    /// 仅删除 VibeAcross 中的本地会话记录，不动工具中的原生会话。
    Local,
    /// 仅删除工具中的原生会话，保留 VibeAcross 本地记录。
    Native,
    /// 先删除工具中的原生会话，成功后再清理本地记录。
    Both,
}

/// 仅删除原生会话的结果。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeDeleteOutcome {
    /// 是否已确认原生会话被删除（包含原本就不存在的情况）。
    pub native_deleted: bool,
    /// 删除前工具中就已不存在该原生会话（此前已在外部被删除）。
    pub native_already_gone: bool,
}

/// 删除会话的结果：如实反映本次实际删除的范围。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOutcome {
    pub scope: DeleteScope,
    /// 原生会话是否已删除（仅当范围包含原生删除时可能为真）。
    pub native_deleted: bool,
    /// 删除前工具中就已不存在该原生会话。
    pub native_already_gone: bool,
    /// VibeAcross 本地记录是否已清理。
    pub local_deleted: bool,
    /// 原生删除成功，但本地状态更新 / 记录清理失败。
    pub local_cleanup_failed: bool,
    /// 部分成功时可诊断的本地失败原因；没有失败时为 null。
    pub local_cleanup_error: Option<String>,
}

/// 删除会话的锁内准备结果。
pub struct DeletePlan {
    pub session_id: String,
    pub scope: DeleteScope,
    /// 准备时本地记录已是 `nativeDeleted`：不重复调用工具删除接口，按幂等处理。
    pub already_marked: bool,
    ctx: Option<ToolContext>,
    native_id: Option<String>,
}

/// 删除准备（锁内）：校验记录存在、原生标识、项目身份、归属与当前工具上下文。
///
/// 能力判定（是否支持删除 / 是否提供稳定原生标识）与存在性预检在
/// [`execute_delete`] 中完成，避免在锁内访问工具。
pub fn prepare_delete(
    conn: &Connection,
    detector: &dyn Detector,
    session_id: &str,
    scope: DeleteScope,
) -> Result<DeletePlan, AppError> {
    // 先确认记录存在，避免对不存在的记录执行任何删除。
    let session = sessions::get(conn, session_id)?;
    if scope == DeleteScope::Local {
        return Ok(DeletePlan {
            session_id: session.id,
            scope,
            already_marked: false,
            ctx: None,
            native_id: None,
        });
    }
    if session.status == SessionStatus::NativeDeleted {
        return Ok(DeletePlan {
            session_id: session.id,
            scope,
            already_marked: true,
            ctx: None,
            native_id: None,
        });
    }

    let native_id = session.native_session_id.clone().ok_or_else(|| {
        AppError::new(
            "SESSION_NO_NATIVE_ID",
            "该会话没有原生会话标识，无法删除工具中的会话。",
        )
    })?;

    let project = projects::get_project(conn, &session.project_id)?;
    let ctx = tool_context(conn, detector, &session.tool_id, Path::new(&project.path))?;

    // 项目身份必须与本地记录一致；项目关联被改写或数据不一致时拒绝执行。
    let (_, association_project) =
        native_claims::association_identity(conn, &session.project_tool_id)?.ok_or_else(|| {
            AppError::new(
                "SESSION_ASSOCIATION_MISSING",
                "该会话所属的项目与工具关联已不存在，已取消删除。",
            )
        })?;
    if association_project != session.project_id {
        return Err(AppError::new(
            "SESSION_IDENTITY_CONFLICT",
            "会话记录的项目身份与当前关联不一致，已取消删除以免误删。",
        ));
    }

    // 归属冲突时拒绝：不能删除已被另一个项目身份认领的原生会话。
    if let Some(owner) = native_claims::owner_project(conn, &ctx.tool_id, &native_id)? {
        if owner != session.project_id {
            return Err(AppError::new(
                "SESSION_NATIVE_CLAIM_CONFLICT",
                "该原生会话归属于另一个项目身份，已取消删除以免误删其它项目的会话。",
            ));
        }
    }

    Ok(DeletePlan {
        session_id: session.id,
        scope,
        already_marked: false,
        ctx: Some(ctx),
        native_id: Some(native_id),
    })
}

/// 删除执行（无锁）：检查原生删除能力、预检存在性并调用工具删除原生会话。
///
/// 仅处理 `Native` / `Both` 的原生删除部分；`Local` 或无原生删除需求时返回占位结果。
pub fn execute_delete(
    plan: &DeletePlan,
    backend: &dyn NativeBackend,
) -> Result<NativeDeleteOutcome, AppError> {
    if plan.scope == DeleteScope::Local {
        return Ok(NativeDeleteOutcome {
            native_deleted: false,
            native_already_gone: false,
        });
    }
    if plan.already_marked {
        return Ok(NativeDeleteOutcome {
            native_deleted: true,
            native_already_gone: true,
        });
    }
    let ctx = plan
        .ctx
        .as_ref()
        .ok_or_else(|| AppError::new("SESSION_ASSOCIATION_MISSING", "缺少原生会话上下文。"))?;
    let native_id = plan
        .native_id
        .as_deref()
        .ok_or_else(|| AppError::new("SESSION_NO_NATIVE_ID", "缺少原生会话标识。"))?;

    let caps = backend.capabilities(&ctx.tool_id);
    match caps.delete {
        Support::Supported => {}
        Support::Unsupported => {
            return Err(AppError::new(
                "NATIVE_DELETE_UNSUPPORTED",
                format!(
                    "{} 不支持删除原生会话，已取消操作；工具中的会话保持不变。",
                    ctx.tool_name
                ),
            ))
        }
        Support::NotVerified => {
            return Err(AppError::new(
                "NATIVE_DELETE_NOT_VERIFIED",
                format!(
                    "尚未核实 {} 的原生会话删除能力，已取消操作以免误删。",
                    ctx.tool_name
                ),
            ))
        }
    }
    if caps.native_id != Support::Supported {
        return Err(AppError::new(
            "NATIVE_DELETE_UNSUPPORTED",
            format!(
                "{} 未提供可用于定位原生会话的稳定标识，已取消删除。",
                ctx.tool_name
            ),
        ));
    }

    // 仅在具备可靠存在性查询能力时预检：既能确认「已不存在」，也能避免删除目标错位
    // （查询按项目目录过滤，命中不了就不会误删其它目录下的会话）。
    let native_already_gone = if backend.can_verify_exists(&ctx.tool_id) {
        backend.get(ctx, native_id)?.is_none()
    } else {
        false
    };

    if !native_already_gone {
        backend.delete(ctx, native_id)?;
    }

    Ok(NativeDeleteOutcome {
        native_deleted: true,
        native_already_gone,
    })
}

/// 删除写回（锁内）：按范围更新本地记录，幂等处理记录已被他处删除或已标记的状态。
///
/// - 本地记录已被他处删除：`localDeleted=true`、`localCleanupFailed=false`；
/// - `Native`：把记录标记为 `nativeDeleted`；失败时 `localCleanupFailed=true`；
/// - `Both`：先标记再清理本地记录；清理失败保留既有部分成功语义与诊断原因。
pub fn commit_delete(
    conn: &Connection,
    plan: &DeletePlan,
    native: NativeDeleteOutcome,
) -> Result<DeleteOutcome, AppError> {
    match plan.scope {
        DeleteScope::Local => {
            sessions::delete(conn, &plan.session_id)?;
            Ok(DeleteOutcome {
                scope: plan.scope,
                native_deleted: false,
                native_already_gone: false,
                local_deleted: true,
                local_cleanup_failed: false,
                local_cleanup_error: None,
            })
        }
        DeleteScope::Native => {
            if !sessions::exists(conn, &plan.session_id)? {
                return Ok(DeleteOutcome {
                    scope: plan.scope,
                    native_deleted: native.native_deleted,
                    native_already_gone: native.native_already_gone,
                    local_deleted: true,
                    local_cleanup_failed: false,
                    local_cleanup_error: None,
                });
            }
            if let Err(error) = sessions::mark_native_deleted(conn, &plan.session_id) {
                return Ok(DeleteOutcome {
                    scope: plan.scope,
                    native_deleted: native.native_deleted,
                    native_already_gone: native.native_already_gone,
                    local_deleted: false,
                    local_cleanup_failed: true,
                    local_cleanup_error: Some(format!(
                        "原生会话已删除，但更新 VibeAcross 本地记录状态失败：{}",
                        error.message
                    )),
                });
            }
            Ok(DeleteOutcome {
                scope: plan.scope,
                native_deleted: native.native_deleted,
                native_already_gone: native.native_already_gone,
                local_deleted: false,
                local_cleanup_failed: false,
                local_cleanup_error: None,
            })
        }
        DeleteScope::Both => {
            if !sessions::exists(conn, &plan.session_id)? {
                return Ok(DeleteOutcome {
                    scope: plan.scope,
                    native_deleted: native.native_deleted,
                    native_already_gone: native.native_already_gone,
                    local_deleted: true,
                    local_cleanup_failed: false,
                    local_cleanup_error: None,
                });
            }
            // 顺序：必须先成功删除原生会话，再清理本地记录；原生失败直接返回，
            // 本地记录保持不变。原生成功后先标记本地状态，确保即使清理失败，
            // 记录也不会继续显示为可恢复的正常会话。
            let mark_error = sessions::mark_native_deleted(conn, &plan.session_id).err();
            match sessions::delete(conn, &plan.session_id) {
                Ok(()) => Ok(DeleteOutcome {
                    scope: plan.scope,
                    native_deleted: native.native_deleted,
                    native_already_gone: native.native_already_gone,
                    local_deleted: true,
                    local_cleanup_failed: false,
                    local_cleanup_error: None,
                }),
                Err(error) => {
                    let mut detail = format!(
                        "原生会话已删除，但清理 VibeAcross 本地记录失败：{}",
                        error.message
                    );
                    if let Some(mark_error) = mark_error {
                        detail.push_str(&format!(
                            "；同时更新本地记录状态失败：{}",
                            mark_error.message
                        ));
                    }
                    Ok(DeleteOutcome {
                        scope: plan.scope,
                        native_deleted: native.native_deleted,
                        native_already_gone: native.native_already_gone,
                        local_deleted: false,
                        local_cleanup_failed: true,
                        local_cleanup_error: Some(detail),
                    })
                }
            }
        }
    }
}

/// 仅删除工具中的原生会话，保留 VibeAcross 本地记录。
///
/// 约束：
///  - 仅在工具**已核实**支持删除、且能提供稳定原生会话标识时才执行；
///    不支持 / 未核实一律如实报错，绝不伪造删除能力；
///  - 目标由本地记录解析出真实原生会话标识，并重新核对其所属项目 / 工具 / 目录
///    与归属登记；身份冲突时拒绝删除，避免误删其它项目的原生会话；
///  - 删除失败直接返回错误，绝不触碰本地记录；
///  - 本地记录已标记为原生删除时不重复调用工具删除接口。
pub fn delete_native_only(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    session_id: &str,
) -> Result<NativeDeleteOutcome, AppError> {
    let plan = prepare_delete(conn, detector, session_id, DeleteScope::Native)?;
    execute_delete(&plan, backend)
}

/// 按照选定范围删除会话，协调原生删除与本地清理的执行顺序及错误处理。
///
/// 严格区分三类数据：
///  - `Local`：只清理本地记录，**绝不**调用任何原生删除操作；
///  - `Native`：只删除原生会话，保留本地记录，并将其标记为 `nativeDeleted`；
///  - `Both`：先成功删除原生会话，再清理本地记录；原生删除失败则保留本地记录。
///
/// `native_session_claims` 不在这里清理：本地删除不能释放仍存在于工具中的原生会话，
/// 原生删除后也保留历史归属，避免同一标识被其它项目误接管。`sessions` 的删除只
/// 级联 / 置空 VibeAcross 自身的关联数据（如 `memory_records.session_id`），不会触碰
/// 用户项目文件、工具会话存储或插件配置。
///
/// 同一连接上的三段式包装；需要锁外调用工具时由命令层分阶段调用。
pub fn delete_session(
    conn: &Connection,
    backend: &dyn NativeBackend,
    detector: &dyn Detector,
    session_id: &str,
    scope: DeleteScope,
) -> Result<DeleteOutcome, AppError> {
    let plan = prepare_delete(conn, detector, session_id, scope)?;
    let native = execute_delete(&plan, backend)?;
    commit_delete(conn, &plan, native)
}
