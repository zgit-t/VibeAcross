//! 命令的窗口来源策略（B7）。
//!
//! 所有已注册应用命令在入口统一调用 [`ensure_caller`]，按 [`COMMAND_POLICIES`]
//! 判定调用来源；未登记命令一律拒绝。窗口 label 由 Tauri 注入的 `WebviewWindow`
//! 提供，不出现在 `invoke` 参数中，前端无法伪造；前端隐藏/禁用按钮仅是 UX。
//!
//! 来源校验先于参数校验、数据库访问与一切外部 I/O。
//!
//! 语义边界：`CONFIRM_REQUIRED_IN_MAIN` 只表示「调用来源不符合要求，须在主窗口
//! 发起」，**不代表后端已经验证用户确认**；主窗口的确认对话框仍是前端 UX 责任。
//! 窗口来源校验与用户确认是两个独立责任。

use crate::error::AppError;
use crate::events::DataDomain;
use crate::models::AppSettings;
use crate::native::DeleteScope;
use rusqlite::Connection;

/// 主窗口 label（`tauri.conf.json` 中声明）。
pub const WINDOW_MAIN: &str = "main";
/// Mini Studio 悬浮窗 label（Stage 5 创建）。
pub const WINDOW_FLOATING: &str = "floating";

/// 命令类型（与接口契约 §3.2 审计表一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyKind {
    /// 只读。
    ReadOnly,
    /// 普通操作（启动/打开/同步等非 DB 写或轻副作用）。
    Operation,
    /// 普通写入（含窗内确认的删除）。
    Write,
    /// 危险操作（原生会话删除 / 移除项目）。
    Danger,
    /// 主窗口专属。
    MainOnly,
}

/// `floating` 窗口对该命令的访问级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatingAccess {
    /// 允许。
    Allowed,
    /// 拒绝（`WINDOW_NOT_ALLOWED`）。
    Denied,
    /// 危险操作被悬浮窗调用（`CONFIRM_REQUIRED_IN_MAIN`）。
    ConfirmRequired,
    /// 允许但带命令专属守卫（`delete_session_scoped` 的 scope、`update_settings` 的字段比较）。
    Conditional,
}

/// 单条命令的调用来源策略。
#[derive(Debug)]
pub struct CommandPolicy {
    pub name: &'static str,
    pub kind: PolicyKind,
    pub floating: FloatingAccess,
    /// 写命令成功后广播 `data-changed` 的领域；只读 / 不写数据时为空。
    pub domains: &'static [DataDomain],
}

const fn main_only(name: &'static str) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::MainOnly,
        floating: FloatingAccess::Denied,
        domains: &[],
    }
}

const fn main_write(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::MainOnly,
        floating: FloatingAccess::Denied,
        domains,
    }
}

const fn read(name: &'static str) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::ReadOnly,
        floating: FloatingAccess::Allowed,
        domains: &[],
    }
}

const fn operation(name: &'static str) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Operation,
        floating: FloatingAccess::Allowed,
        domains: &[],
    }
}

const fn operation_write(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Operation,
        floating: FloatingAccess::Allowed,
        domains,
    }
}

const fn write(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Write,
        floating: FloatingAccess::Allowed,
        domains,
    }
}

const fn guarded_write(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Write,
        floating: FloatingAccess::Conditional,
        domains,
    }
}

const fn danger_confirm(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Danger,
        floating: FloatingAccess::ConfirmRequired,
        domains,
    }
}

const fn danger_guarded(name: &'static str, domains: &'static [DataDomain]) -> CommandPolicy {
    CommandPolicy {
        name,
        kind: PolicyKind::Danger,
        floating: FloatingAccess::Conditional,
        domains,
    }
}

/// 未登记命令的兜底策略：一律拒绝。正常运行中不应命中。
static UNKNOWN_POLICY: CommandPolicy = CommandPolicy {
    name: "<unknown>",
    kind: PolicyKind::MainOnly,
    floating: FloatingAccess::Denied,
    domains: &[],
};

/// 完整命令权限表（70 条已注册命令；与 `generate_handler!` 逐项一致由测试强制校验）。
pub const COMMAND_POLICIES: &[CommandPolicy] = &[
    // ---- 基础 / 模板 ----
    main_only("greet"),
    main_only("app_info"),
    main_only("open_external_url"),
    // ---- 快照与项目 ----
    read("get_workspace_snapshot"),
    read("list_projects"),
    read("get_project"),
    main_write("create_project", &[DataDomain::Projects]),
    main_write("import_project", &[DataDomain::Projects]),
    main_write("rename_project", &[DataDomain::Projects]),
    main_write("update_project_description", &[DataDomain::Projects]),
    write("set_project_favorite", &[DataDomain::Projects]),
    main_write("touch_project_opened", &[DataDomain::Projects]),
    main_write("relocate_project", &[DataDomain::Projects]),
    danger_confirm(
        "remove_project",
        &[
            DataDomain::Projects,
            DataDomain::Sessions,
            DataDomain::Tasks,
        ],
    ),
    main_only("check_project_health"),
    operation("open_project_dir"),
    write("set_project_tool", &[DataDomain::Projects]),
    operation_write("launch_project", &[DataDomain::Projects]),
    // ---- 设置 ----
    read("get_settings"),
    guarded_write("update_settings", &[DataDomain::Settings]),
    // ---- 备份 ----
    main_only("get_storage_info"),
    main_only("suggested_backup_file_name"),
    main_only("create_backup"),
    main_only("inspect_backup"),
    main_write(
        "restore_backup",
        &[
            DataDomain::Projects,
            DataDomain::Sessions,
            DataDomain::Tasks,
            DataDomain::Tools,
            DataDomain::Workspace,
            DataDomain::Settings,
        ],
    ),
    // ---- 诊断 ----
    main_only("get_diagnostics_info"),
    main_only("get_diagnostics_content"),
    main_only("clear_diagnostics"),
    main_only("open_diagnostics_location"),
    main_only("suggested_diagnostics_file_name"),
    main_only("export_diagnostics"),
    // ---- 工具 ----
    main_only("list_tools"),
    main_write("detect_tools", &[DataDomain::Tools]),
    main_write("revalidate_tool", &[DataDomain::Tools]),
    main_write("add_tool", &[DataDomain::Tools]),
    main_write("update_tool", &[DataDomain::Tools]),
    main_write("remove_tool", &[DataDomain::Tools, DataDomain::Projects]),
    main_write("set_default_tool", &[DataDomain::Tools]),
    main_only("resolve_tool_command"),
    // ---- 任务 ----
    read("list_tasks"),
    main_only("get_task"),
    write("create_task", &[DataDomain::Tasks]),
    write("update_task", &[DataDomain::Tasks]),
    write("set_task_status", &[DataDomain::Tasks]),
    write("delete_task", &[DataDomain::Tasks]),
    read("task_stats"),
    // ---- 工作上下文 ----
    main_only("global_search"),
    read("list_workspace_sessions"),
    main_only("last_workspace_session"),
    write("create_workspace_session", &[DataDomain::Workspace]),
    write("update_workspace_session", &[DataDomain::Workspace]),
    write("delete_workspace_session", &[DataDomain::Workspace]),
    operation_write(
        "restore_workspace_session",
        &[DataDomain::Workspace, DataDomain::Projects],
    ),
    // ---- 项目 × 工具关联 ----
    main_only("list_project_tools"),
    main_only("list_projects_for_tool"),
    main_write("add_project_tool", &[DataDomain::Projects]),
    main_write(
        "remove_project_tool",
        &[DataDomain::Projects, DataDomain::Sessions],
    ),
    // ---- 会话（本地记录）----
    read("list_sessions"),
    main_only("get_session"),
    main_write("create_session", &[DataDomain::Sessions]),
    write("rename_session", &[DataDomain::Sessions]),
    main_write("set_session_status", &[DataDomain::Sessions]),
    main_write("touch_session", &[DataDomain::Sessions]),
    danger_guarded("delete_session_scoped", &[DataDomain::Sessions]),
    read("session_capabilities"),
    // ---- 原生会话 ----
    main_only("list_native_sessions"),
    operation_write("sync_native_sessions", &[DataDomain::Sessions]),
    operation_write(
        "create_native_session",
        &[DataDomain::Sessions, DataDomain::Projects],
    ),
    operation_write(
        "restore_native_session",
        &[DataDomain::Sessions, DataDomain::Projects],
    ),
    write("rename_native_session", &[DataDomain::Sessions]),
];

/// 按命令名查询策略；未登记命令返回拒绝策略（兜底）。
pub fn policy_for(command: &str) -> &'static CommandPolicy {
    COMMAND_POLICIES
        .iter()
        .find(|policy| policy.name == command)
        .unwrap_or(&UNKNOWN_POLICY)
}

fn window_not_allowed(policy: &CommandPolicy, reason: &str) -> AppError {
    AppError::new(
        "WINDOW_NOT_ALLOWED",
        format!("命令 {} 不允许由当前窗口调用：{reason}", policy.name),
    )
}

/// 统一来源校验核心（按 label 判定，便于单测）。
///
/// - `main`：始终允许（全部已登记命令）。
/// - `floating`：按 `floating` 字段；`Conditional` 在基础校验通过后由命令专属守卫继续判定。
/// - 其它 label：一律拒绝。
pub fn ensure_caller_label(label: &str, policy: &CommandPolicy) -> Result<(), AppError> {
    // 未登记策略的命令一律拒绝，与调用来源无关（保险：防止新增命令漏登记策略）。
    if policy.name == UNKNOWN_POLICY.name {
        return Err(AppError::new(
            "WINDOW_NOT_ALLOWED",
            "该命令未登记调用来源策略，已拒绝执行。",
        ));
    }
    match label {
        WINDOW_MAIN => Ok(()),
        WINDOW_FLOATING => match policy.floating {
            FloatingAccess::Allowed | FloatingAccess::Conditional => Ok(()),
            FloatingAccess::Denied => Err(window_not_allowed(policy, "该命令仅限主窗口")),
            FloatingAccess::ConfirmRequired => Err(AppError::new(
                "CONFIRM_REQUIRED_IN_MAIN",
                format!("命令 {} 属于危险操作，须在主窗口确认后执行。", policy.name),
            )),
        },
        other => Err(window_not_allowed(
            policy,
            &format!("未知的调用窗口来源「{other}」"),
        )),
    }
}

/// 所有已注册命令入口统一调用的来源校验器。
///
/// `window` 由 Tauri 注入；使用 [`policy_for`] 查表，未登记命令一律拒绝。
pub fn ensure_caller(
    window: &tauri::WebviewWindow,
    policy: &CommandPolicy,
) -> Result<(), AppError> {
    ensure_caller_label(window.label(), policy)
}

/// `delete_session_scoped` 的 scope 守卫：非主窗口只允许 `local`。
///
/// 必须在任何数据库访问、原生进程调用之前执行；`native` / `both` 直接返回
/// `CONFIRM_REQUIRED_IN_MAIN`（不查库、不泄露 `id` 是否存在）。
pub fn ensure_delete_scope_label(label: &str, scope: DeleteScope) -> Result<(), AppError> {
    if label != WINDOW_MAIN && scope != DeleteScope::Local {
        return Err(AppError::new(
            "CONFIRM_REQUIRED_IN_MAIN",
            "删除工具中的原生会话须在主窗口确认后执行。",
        ));
    }
    Ok(())
}

/// `update_settings` 的字段守卫：非主窗口只允许修改 `theme`，其余字段必须与当前存储值一致。
///
/// 由命令层在同一数据库连接内、写入之前调用（与写入共享同一把连接锁，
/// 避免检查与写入之间的竞争）。字段不一致 → `WINDOW_NOT_ALLOWED`，不落库。
pub fn ensure_update_settings_label(
    label: &str,
    conn: &Connection,
    incoming: &AppSettings,
) -> Result<(), AppError> {
    if label != WINDOW_MAIN {
        crate::settings::ensure_floating_update_allowed(conn, incoming)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_table_has_no_duplicate_names() {
        let mut names: Vec<&str> = COMMAND_POLICIES.iter().map(|p| p.name).collect();
        names.sort_unstable();
        let total = names.len();
        names.dedup();
        assert_eq!(total, names.len(), "策略表存在重复命令名");
        assert_eq!(total, 70, "当前应登记 70 条已注册命令");
    }

    #[test]
    fn main_window_is_allowed_for_every_policy() {
        for policy in COMMAND_POLICIES {
            assert!(
                ensure_caller_label(WINDOW_MAIN, policy).is_ok(),
                "main 应允许执行 {}",
                policy.name
            );
        }
    }

    #[test]
    fn floating_access_matches_policy_kind() {
        for policy in COMMAND_POLICIES {
            match ensure_caller_label(WINDOW_FLOATING, policy) {
                Ok(()) => assert!(
                    matches!(
                        policy.floating,
                        FloatingAccess::Allowed | FloatingAccess::Conditional
                    ),
                    "{} 的 floating 校验结果与策略不一致",
                    policy.name
                ),
                Err(error) => match policy.floating {
                    FloatingAccess::Denied => assert_eq!(error.code, "WINDOW_NOT_ALLOWED"),
                    FloatingAccess::ConfirmRequired => {
                        assert_eq!(error.code, "CONFIRM_REQUIRED_IN_MAIN")
                    }
                    other => panic!("{} 不应被拒绝（{:?}）", policy.name, other),
                },
            }
            if policy.kind == PolicyKind::MainOnly {
                assert_eq!(
                    ensure_caller_label(WINDOW_FLOATING, policy)
                        .unwrap_err()
                        .code,
                    "WINDOW_NOT_ALLOWED",
                    "主窗口专属命令 {} 必须拒绝悬浮窗",
                    policy.name
                );
            }
        }
    }

    #[test]
    fn unknown_window_label_and_unknown_command_are_denied() {
        let policy = policy_for("list_projects");
        assert_eq!(
            ensure_caller_label("other", policy).unwrap_err().code,
            "WINDOW_NOT_ALLOWED"
        );

        let unknown = policy_for("no_such_command");
        assert!(unknown.domains.is_empty());
        assert_eq!(
            ensure_caller_label(WINDOW_MAIN, unknown).unwrap_err().code,
            "WINDOW_NOT_ALLOWED",
            "未登记命令即使来自 main 也必须拒绝"
        );
        assert_eq!(
            ensure_caller_label(WINDOW_FLOATING, unknown)
                .unwrap_err()
                .code,
            "WINDOW_NOT_ALLOWED"
        );
    }

    #[test]
    fn read_only_policies_have_no_domains_and_write_policies_do() {
        for policy in COMMAND_POLICIES {
            if policy.kind == PolicyKind::ReadOnly {
                assert!(
                    policy.domains.is_empty(),
                    "只读命令 {} 不应广播 data-changed",
                    policy.name
                );
            }
            if policy.kind == PolicyKind::Write {
                assert!(
                    !policy.domains.is_empty(),
                    "写命令 {} 应声明 data-changed 领域",
                    policy.name
                );
            }
            if policy.kind == PolicyKind::Danger {
                assert!(
                    !policy.domains.is_empty(),
                    "危险命令 {} 应声明 data-changed 领域",
                    policy.name
                );
                assert!(
                    matches!(
                        policy.floating,
                        FloatingAccess::ConfirmRequired | FloatingAccess::Conditional
                    ),
                    "危险命令 {} 必须拒绝或条件允许悬浮窗",
                    policy.name
                );
            }
        }
    }

    #[test]
    fn delete_scope_guard_allows_only_local_from_non_main() {
        assert!(ensure_delete_scope_label(WINDOW_MAIN, DeleteScope::Local).is_ok());
        assert!(ensure_delete_scope_label(WINDOW_MAIN, DeleteScope::Native).is_ok());
        assert!(ensure_delete_scope_label(WINDOW_MAIN, DeleteScope::Both).is_ok());

        assert!(ensure_delete_scope_label(WINDOW_FLOATING, DeleteScope::Local).is_ok());
        assert_eq!(
            ensure_delete_scope_label(WINDOW_FLOATING, DeleteScope::Native)
                .unwrap_err()
                .code,
            "CONFIRM_REQUIRED_IN_MAIN"
        );
        assert_eq!(
            ensure_delete_scope_label(WINDOW_FLOATING, DeleteScope::Both)
                .unwrap_err()
                .code,
            "CONFIRM_REQUIRED_IN_MAIN"
        );
    }

    #[test]
    fn remove_project_requires_main_for_floating() {
        let policy = policy_for("remove_project");
        assert_eq!(
            ensure_caller_label(WINDOW_FLOATING, policy)
                .unwrap_err()
                .code,
            "CONFIRM_REQUIRED_IN_MAIN"
        );
        assert!(ensure_caller_label(WINDOW_MAIN, policy).is_ok());
    }

    #[test]
    fn floating_update_settings_only_allows_theme_change() {
        let db = crate::db::Database::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        let current = crate::settings::get_settings(&conn).unwrap();

        // 仅修改 theme：允许（校验详情由 settings::update_settings 负责）。
        let mut theme_only = current.clone();
        theme_only.theme = Some("dark".to_string());
        assert!(ensure_update_settings_label(WINDOW_FLOATING, &conn, &theme_only).is_ok());

        // 夹带任何其它字段差异：WINDOW_NOT_ALLOWED。
        let mut language = current.clone();
        language.language = Some("en-US".to_string());
        assert_eq!(
            ensure_update_settings_label(WINDOW_FLOATING, &conn, &language)
                .unwrap_err()
                .code,
            "WINDOW_NOT_ALLOWED"
        );

        let mut auto_update = current.clone();
        auto_update.auto_update = !current.auto_update;
        assert_eq!(
            ensure_update_settings_label(WINDOW_FLOATING, &conn, &auto_update)
                .unwrap_err()
                .code,
            "WINDOW_NOT_ALLOWED"
        );

        let mut flags = current.clone();
        flags.show_last_context_on_startup = !current.show_last_context_on_startup;
        assert_eq!(
            ensure_update_settings_label(WINDOW_FLOATING, &conn, &flags)
                .unwrap_err()
                .code,
            "WINDOW_NOT_ALLOWED"
        );

        let mut folder = current.clone();
        folder.default_project_folder = Some("C:/somewhere/else".to_string());
        assert_eq!(
            ensure_update_settings_label(WINDOW_FLOATING, &conn, &folder)
                .unwrap_err()
                .code,
            "WINDOW_NOT_ALLOWED"
        );

        // 主窗口不受此限制。
        assert!(ensure_update_settings_label(WINDOW_MAIN, &conn, &language).is_ok());
    }
}
