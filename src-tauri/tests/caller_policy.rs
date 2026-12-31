//! B7 调用来源策略一致性测试：策略表与实际注册命令必须逐项一致。

use vibeacross_lib::caller::{
    ensure_delete_scope_label, ensure_update_settings_label, policy_for, FloatingAccess,
    PolicyKind, COMMAND_POLICIES, WINDOW_FLOATING, WINDOW_MAIN,
};
use vibeacross_lib::db::Database;
use vibeacross_lib::error::{AppError, ErrorKind};
use vibeacross_lib::native::DeleteScope;
use vibeacross_lib::settings;

/// 解析 `lib.rs` 中 `generate_handler![...]` 的命令标识集合（去掉模块路径）。
fn registered_commands() -> Vec<String> {
    let source = include_str!("../src/lib.rs");
    let start = source
        .find("generate_handler![")
        .expect("lib.rs 应包含 generate_handler!");
    let rest = &source[start + "generate_handler![".len()..];
    let end = rest.find(']').expect("generate_handler! 应以 ] 结束");
    rest[..end]
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.rsplit("::").next().unwrap_or(entry).to_string())
        .collect()
}

#[test]
fn policy_table_matches_registered_commands_exactly() {
    let registered = registered_commands();
    let mut registered_sorted = registered.clone();
    registered_sorted.sort();
    registered_sorted.dedup();
    assert_eq!(
        registered.len(),
        registered_sorted.len(),
        "generate_handler! 中存在重复注册"
    );
    assert_eq!(registered.len(), 70, "当前应注册 70 条命令");

    let mut polices: Vec<&str> = COMMAND_POLICIES.iter().map(|p| p.name).collect();
    polices.sort_unstable();
    let total = polices.len();
    polices.dedup();
    assert_eq!(total, polices.len(), "策略表存在重复命令名");

    let mut missing: Vec<&str> = registered
        .iter()
        .map(String::as_str)
        .filter(|name| !polices.contains(name))
        .collect();
    let mut extra: Vec<&str> = polices
        .iter()
        .copied()
        .filter(|name| !registered_sorted.iter().any(|r| r == name))
        .collect();
    missing.sort_unstable();
    extra.sort_unstable();
    assert!(missing.is_empty(), "已注册但未登记策略的命令：{missing:?}");
    assert!(extra.is_empty(), "登记了策略但未注册的命令：{extra:?}");
}

#[test]
fn unregistered_delete_session_has_no_policy() {
    assert!(!registered_commands().iter().any(|n| n == "delete_session"));
    assert_eq!(policy_for("delete_session").name, "<unknown>");
}

#[test]
fn every_registered_command_calls_ensure_caller_in_source() {
    let sources = format!(
        "{}\n{}",
        include_str!("../src/commands.rs"),
        include_str!("../src/lib.rs")
    );
    for name in registered_commands() {
        let needle = format!("policy_for(\"{name}\")");
        assert!(
            sources.contains(&needle),
            "命令 {name} 未在入口调用 ensure_caller(policy_for(\"{name}\"))"
        );
    }
    // 未注册的旧函数不应携带策略调用。
    assert!(!sources.contains("policy_for(\"delete_session\")"));
}

#[test]
fn window_policies_and_guards_enforce_contract() {
    // 危险操作：悬浮窗调用必须被告知到主窗口确认。
    assert_eq!(
        vibeacross_lib::caller::ensure_caller_label(WINDOW_FLOATING, policy_for("remove_project"))
            .unwrap_err()
            .code,
        "CONFIRM_REQUIRED_IN_MAIN"
    );
    // 主窗口专属：WINDOW_NOT_ALLOWED。
    assert_eq!(
        vibeacross_lib::caller::ensure_caller_label(WINDOW_FLOATING, policy_for("create_project"))
            .unwrap_err()
            .code,
        "WINDOW_NOT_ALLOWED"
    );
    // 白名单内只读：允许。
    assert!(vibeacross_lib::caller::ensure_caller_label(
        WINDOW_FLOATING,
        policy_for("list_projects")
    )
    .is_ok());

    // 删除范围守卫：悬浮窗只允许 local。
    assert!(ensure_delete_scope_label(WINDOW_FLOATING, DeleteScope::Local).is_ok());
    assert_eq!(
        ensure_delete_scope_label(WINDOW_FLOATING, DeleteScope::Both)
            .unwrap_err()
            .code,
        "CONFIRM_REQUIRED_IN_MAIN"
    );
    assert!(ensure_delete_scope_label(WINDOW_MAIN, DeleteScope::Both).is_ok());

    // 两个错误码归入校验类且不可重试。
    for code in ["WINDOW_NOT_ALLOWED", "CONFIRM_REQUIRED_IN_MAIN"] {
        let error = AppError::new(code, "被拒绝");
        assert_eq!(error.kind, ErrorKind::Validation);
        assert!(!error.retryable);
    }
}

#[test]
fn policy_table_shape_is_consistent() {
    let mut floating_allowed_writes = 0;
    for policy in COMMAND_POLICIES {
        match policy.kind {
            PolicyKind::ReadOnly => {
                assert!(
                    policy.domains.is_empty(),
                    "{} 只读不应广播事件",
                    policy.name
                )
            }
            PolicyKind::Write => {
                assert!(
                    !policy.domains.is_empty(),
                    "{} 写命令应声明领域",
                    policy.name
                );
                if policy.floating == FloatingAccess::Allowed {
                    floating_allowed_writes += 1;
                }
            }
            PolicyKind::Danger => {
                assert!(
                    !policy.domains.is_empty(),
                    "{} 危险命令应声明领域",
                    policy.name
                );
                assert!(matches!(
                    policy.floating,
                    FloatingAccess::ConfirmRequired | FloatingAccess::Conditional
                ));
            }
            PolicyKind::MainOnly => {
                assert_eq!(policy.floating, FloatingAccess::Denied, "{}", policy.name)
            }
            PolicyKind::Operation => {}
        }
    }
    assert!(floating_allowed_writes > 0, "应存在悬浮窗允许的写命令");
}

#[test]
fn floating_settings_guard_rejects_other_fields_without_writing() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn().unwrap();
    let before = settings::get_settings(&conn).unwrap();

    let mut incoming = before.clone();
    incoming.theme = Some("dark".to_string());
    incoming.language = Some("en-US".to_string());
    let error = ensure_update_settings_label(WINDOW_FLOATING, &conn, &incoming).unwrap_err();
    assert_eq!(error.code, "WINDOW_NOT_ALLOWED");

    let after = settings::get_settings(&conn).unwrap();
    assert_eq!(after.theme, before.theme, "被拒绝的请求不得写入主题");
    assert_eq!(after.language, before.language, "被拒绝的请求不得写入语言");

    // 仅修改主题时守卫放行。
    let mut theme_only = before.clone();
    theme_only.theme = Some("dark".to_string());
    assert!(ensure_update_settings_label(WINDOW_FLOATING, &conn, &theme_only).is_ok());
    // 主窗口可以修改其它字段。
    assert!(ensure_update_settings_label(WINDOW_MAIN, &conn, &incoming).is_ok());
}
