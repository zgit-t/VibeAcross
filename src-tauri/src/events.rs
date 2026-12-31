//! 跨窗口事件契约（B7）。
//!
//! 后端只发出「失效通知」与路由指令，不推送业务数据体：
//! - `vibeacross://data-changed`：写命令成功后广播 `{ domain, source }`；
//! - `vibeacross://navigate`：`open_main_window`（Stage 5）定向发往 `main`；
//! - `vibeacross://floating-visibility`：悬浮窗显隐（Stage 5）；
//! - `vibeacross://theme-changed`：主题切换（Stage 3 前端）。
//!
//! 事件发送通过 [`EventSink`] 抽象，命令层与测试都不直接依赖窗口系统；
//! 真实应用使用 [`TauriEventSink`]。事件发送失败只记诊断日志，不影响命令结果。

use crate::error::AppError;

/// 数据失效通知（写命令成功 / 后端后台写操作）。
pub const EVENT_DATA_CHANGED: &str = "vibeacross://data-changed";
/// 主窗口路由指令（Stage 5 接入完整字段）。
pub const EVENT_NAVIGATE: &str = "vibeacross://navigate";
/// 悬浮窗显隐通知（Stage 5）。
pub const EVENT_FLOATING_VISIBILITY: &str = "vibeacross://floating-visibility";
/// 主题切换通知（Stage 3 前端发出）。
pub const EVENT_THEME_CHANGED: &str = "vibeacross://theme-changed";

/// `data-changed` 的领域枚举；一次写命令可影响一个或多个领域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataDomain {
    Projects,
    Sessions,
    Tasks,
    Tools,
    Workspace,
    Settings,
}

impl DataDomain {
    pub fn as_str(self) -> &'static str {
        match self {
            DataDomain::Projects => "projects",
            DataDomain::Sessions => "sessions",
            DataDomain::Tasks => "tasks",
            DataDomain::Tools => "tools",
            DataDomain::Workspace => "workspace",
            DataDomain::Settings => "settings",
        }
    }

    /// 全部领域（用于备份恢复等整体替换数据的场景）。
    pub const ALL: [DataDomain; 6] = [
        DataDomain::Projects,
        DataDomain::Sessions,
        DataDomain::Tasks,
        DataDomain::Tools,
        DataDomain::Workspace,
        DataDomain::Settings,
    ];
}

/// 事件发送抽象：生产环境为 Tauri 窗口系统，测试使用记录桩。
pub trait EventSink: Send + Sync {
    /// 向全部窗口广播事件。
    fn emit(&self, event: &str, payload: &serde_json::Value) -> Result<(), String>;
    /// 向指定 label 的窗口定向发送事件。
    fn emit_to(&self, target: &str, event: &str, payload: &serde_json::Value)
        -> Result<(), String>;
}

/// 真实 Tauri 事件出口。
pub struct TauriEventSink<'a> {
    app: &'a tauri::AppHandle,
}

impl<'a> TauriEventSink<'a> {
    pub fn new(app: &'a tauri::AppHandle) -> Self {
        Self { app }
    }
}

impl EventSink for TauriEventSink<'_> {
    fn emit(&self, event: &str, payload: &serde_json::Value) -> Result<(), String> {
        use tauri::Emitter;
        self.app
            .emit(event, payload.clone())
            .map_err(|error| error.to_string())
    }

    fn emit_to(
        &self,
        target: &str,
        event: &str,
        payload: &serde_json::Value,
    ) -> Result<(), String> {
        use tauri::Emitter;
        self.app
            .emit_to(target, event, payload.clone())
            .map_err(|error| error.to_string())
    }
}

/// 仅在命令成功时广播 `data-changed`；`payload` 只含 `domain` 与 `source`，无业务数据。
///
/// 某领域发送失败只写诊断日志，不影响命令结果，也不阻断后续领域。
pub fn notify_data_changed<T>(
    sink: &dyn EventSink,
    source: &str,
    domains: &[DataDomain],
    result: &Result<T, AppError>,
) {
    if result.is_err() {
        return;
    }
    for domain in domains {
        let payload = serde_json::json!({
            "domain": domain.as_str(),
            "source": source,
        });
        if let Err(error) = sink.emit(EVENT_DATA_CHANGED, &payload) {
            crate::native::diagnostics::warn(
                "event",
                &format!(
                    "发送 {} 失败（domain={}，source={source}）：{error}",
                    EVENT_DATA_CHANGED,
                    domain.as_str()
                ),
            );
        }
    }
}

/// 按命令名查询其影响领域并广播 `data-changed`（命令层统一入口）。
///
/// 未登记策略、无影响领域（只读）或命令失败时不发送。
pub fn notify_command_event<T>(
    sink: &dyn EventSink,
    source: &str,
    command: &str,
    result: &Result<T, AppError>,
) {
    let policy = crate::caller::policy_for(command);
    if policy.domains.is_empty() {
        return;
    }
    notify_data_changed(sink, source, policy.domains, result);
}

/// 命令层使用的真实出口：构造 [`TauriEventSink`] 并广播命令对应领域的事件。
pub fn emit_command_event<T>(
    app: &tauri::AppHandle,
    source: &str,
    command: &str,
    result: &Result<T, AppError>,
) {
    let sink = TauriEventSink::new(app);
    notify_command_event(&sink, source, command, result);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// 记录所有发送的事件；可配置为返回错误以验证失败被吞掉。
    struct RecordingSink {
        fail: bool,
        events: Mutex<Vec<(Option<String>, String, serde_json::Value)>>,
    }

    impl RecordingSink {
        fn new() -> Self {
            Self {
                fail: false,
                events: Mutex::new(Vec::new()),
            }
        }

        fn failing() -> Self {
            Self {
                fail: true,
                events: Mutex::new(Vec::new()),
            }
        }

        fn take(&self) -> Vec<(Option<String>, String, serde_json::Value)> {
            std::mem::take(&mut *self.events.lock().unwrap())
        }
    }

    impl EventSink for RecordingSink {
        fn emit(&self, event: &str, payload: &serde_json::Value) -> Result<(), String> {
            if self.fail {
                return Err("模拟发送失败".to_string());
            }
            self.events
                .lock()
                .unwrap()
                .push((None, event.to_string(), payload.clone()));
            Ok(())
        }

        fn emit_to(
            &self,
            target: &str,
            event: &str,
            payload: &serde_json::Value,
        ) -> Result<(), String> {
            if self.fail {
                return Err("模拟发送失败".to_string());
            }
            self.events.lock().unwrap().push((
                Some(target.to_string()),
                event.to_string(),
                payload.clone(),
            ));
            Ok(())
        }
    }

    #[test]
    fn event_names_follow_contract() {
        assert_eq!(EVENT_DATA_CHANGED, "vibeacross://data-changed");
        assert_eq!(EVENT_NAVIGATE, "vibeacross://navigate");
        assert_eq!(
            EVENT_FLOATING_VISIBILITY,
            "vibeacross://floating-visibility"
        );
        assert_eq!(EVENT_THEME_CHANGED, "vibeacross://theme-changed");
    }

    #[test]
    fn domain_strings_match_contract() {
        let names: Vec<&str> = DataDomain::ALL.iter().map(|d| d.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "projects",
                "sessions",
                "tasks",
                "tools",
                "workspace",
                "settings"
            ]
        );
    }

    #[test]
    fn data_changed_emits_only_on_success_with_exact_payload() {
        let sink = RecordingSink::new();
        let ok: Result<(), AppError> = Ok(());
        notify_data_changed(&sink, "main", &[DataDomain::Tasks], &ok);
        let events = sink.take();
        assert_eq!(events.len(), 1);
        let (target, event, payload) = &events[0];
        assert!(target.is_none(), "data-changed 为广播，非定向");
        assert_eq!(event, EVENT_DATA_CHANGED);
        assert_eq!(
            payload,
            &serde_json::json!({ "domain": "tasks", "source": "main" })
        );
        assert_eq!(
            payload.as_object().unwrap().len(),
            2,
            "payload 只含 domain 与 source"
        );

        // 失败不发。
        let err: Result<(), AppError> = Err(AppError::new("TASK_TITLE_EMPTY", "标题为空"));
        notify_data_changed(&sink, "main", &[DataDomain::Tasks], &err);
        assert!(sink.take().is_empty());
    }

    #[test]
    fn sink_failure_is_logged_not_propagated() {
        let sink = RecordingSink::failing();
        let ok: Result<String, AppError> = Ok("x".to_string());
        // 不 panic、不返回错误：命令结果不受事件发送失败影响。
        notify_data_changed(&sink, "floating", &[DataDomain::Projects], &ok);
    }

    #[test]
    fn command_event_uses_policy_domains() {
        let sink = RecordingSink::new();
        let ok: Result<(), AppError> = Ok(());

        // 写命令：按策略表发出对应领域。
        notify_command_event(&sink, "main", "create_task", &ok);
        let events = sink.take();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].1, EVENT_DATA_CHANGED);
        assert_eq!(events[0].2["domain"], "tasks");
        assert_eq!(events[0].2["source"], "main");

        // 只读命令：不发任何事件。
        notify_command_event(&sink, "main", "list_tasks", &ok);
        assert!(sink.take().is_empty());

        // 未知命令：不发任何事件。
        notify_command_event(&sink, "main", "no_such_command", &ok);
        assert!(sink.take().is_empty());

        // 多领域命令：逐个领域各发一条，均无业务数据。
        notify_command_event(&sink, "main", "remove_project", &ok);
        let events = sink.take();
        let domains: Vec<String> = events
            .iter()
            .map(|(_, _, payload)| payload["domain"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(domains, vec!["projects", "sessions", "tasks"]);
        for (_, event, payload) in &events {
            assert_eq!(event, EVENT_DATA_CHANGED);
            assert_eq!(payload.as_object().unwrap().len(), 2);
        }

        // 失败命令：即使有领域也不发。
        let err: Result<(), AppError> = Err(AppError::new("PROJECT_NOT_FOUND", "未找到项目"));
        notify_command_event(&sink, "main", "remove_project", &err);
        assert!(sink.take().is_empty());
    }
}
