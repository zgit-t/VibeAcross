use serde::Serialize;
use tauri::Manager;

pub mod backup;
pub mod caller;
pub mod commands;
pub mod db;
pub mod error;
pub mod events;
pub mod health;
pub mod launch;
pub mod migrations;
pub mod models;
pub mod native;
pub mod native_claims;
mod path_probe;
pub mod project_tools;
pub mod projects;
pub mod search;
pub mod sessions;
pub mod settings;
pub mod shared_context;
pub mod shell;
pub mod snapshot;
pub mod tasks;
pub mod tools;
pub mod workspace;

/// 应用基础信息，返回给前端的只读结构。
#[derive(Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

/// 生成 UTC ISO 8601 时间戳（毫秒精度），用于所有持久化时间字段。
pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// 最小通信示例：接收前端传入的名称并返回问候语。
/// 演示命令；前端仅 `AboutDialog → GreetingDemo` 与 `useBackendInfo` 使用，计划在 Stage 4 随旧页面一并移除（本阶段仅标注）。
#[tauri::command]
fn greet(window: tauri::WebviewWindow, name: &str) -> Result<String, error::AppError> {
    let started = std::time::Instant::now();
    let event_app = window.app_handle().clone();
    let event_label = window.label().to_string();
    let result: Result<String, error::AppError> = (|| {
        caller::ensure_caller(&window, caller::policy_for("greet"))?;
        Ok(format!("你好，{name}！VibeAcross 的 Rust 后端已就绪。"))
    })();
    native::diagnostics::log_command("greet", started.elapsed(), &result);
    events::emit_command_event(&event_app, &event_label, "greet", &result);
    result
}

/// 返回应用名称、版本与所在平台，供前端展示。
#[tauri::command]
fn app_info(window: tauri::WebviewWindow) -> Result<AppInfo, error::AppError> {
    let started = std::time::Instant::now();
    let event_app = window.app_handle().clone();
    let event_label = window.label().to_string();
    let result: Result<AppInfo, error::AppError> = (|| {
        caller::ensure_caller(&window, caller::policy_for("app_info"))?;
        Ok(AppInfo {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            platform: std::env::consts::OS.to_string(),
        })
    })();
    native::diagnostics::log_command("app_info", started.elapsed(), &result);
    events::emit_command_event(&event_app, &event_label, "app_info", &result);
    result
}

/// 使用系统默认程序打开一个 http/https 链接（协议由后端校验；在阻塞线程池执行）。
#[tauri::command]
async fn open_external_url(
    window: tauri::WebviewWindow,
    url: String,
) -> Result<(), error::AppError> {
    let started = std::time::Instant::now();
    let event_app = window.app_handle().clone();
    let event_label = window.label().to_string();
    let result: Result<(), error::AppError> = async move {
        caller::ensure_caller(&window, caller::policy_for("open_external_url"))?;
        tauri::async_runtime::spawn_blocking(move || shell::open_url(&url))
            .await
            .map_err(|error| {
                error::AppError::new("TASK_JOIN_FAILED", format!("后台任务执行失败：{error}"))
            })?
    }
    .await;
    native::diagnostics::log_command("open_external_url", started.elapsed(), &result);
    events::emit_command_event(&event_app, &event_label, "open_external_url", &result);
    result
}

/// 初始化数据库：数据目录位于系统应用数据目录下，绝不写入源码或安装目录。
fn init_database(app: &tauri::AppHandle) -> Result<db::Database, Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    let database = db::Database::open(data_dir.join("vibeacross.db"))?;
    Ok(database)
}

/// 构建并运行 Tauri 应用。命令在此集中注册。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let database = init_database(app.handle())?;
            // B3：启动时统一清理一次失效的默认工具标记（读路径不再写库）。
            {
                let conn = database.conn()?;
                tools::service::sanitize_default(&conn)?;
                // 读取 `diagnostics_verbose` KV 初始化诊断日志级别（默认仅 warn/error）。
                let verbose = settings::diagnostics_verbose_enabled(&conn).unwrap_or(false);
                native::diagnostics::set_verbose(verbose);
            }
            app.manage(database);
            // 受控启动所需的进程启动器与重复启动防抖状态。
            app.manage(launch::SystemLauncher::new());
            app.manage(launch::LaunchGuard::new());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            app_info,
            open_external_url,
            commands::get_workspace_snapshot,
            commands::list_projects,
            commands::get_project,
            commands::create_project,
            commands::import_project,
            commands::rename_project,
            commands::update_project_description,
            commands::set_project_favorite,
            commands::touch_project_opened,
            commands::relocate_project,
            commands::remove_project,
            commands::check_project_health,
            commands::open_project_dir,
            commands::set_project_tool,
            commands::launch_project,
            commands::get_settings,
            commands::update_settings,
            commands::get_storage_info,
            commands::suggested_backup_file_name,
            commands::create_backup,
            commands::inspect_backup,
            commands::restore_backup,
            commands::get_diagnostics_info,
            commands::get_diagnostics_content,
            commands::clear_diagnostics,
            commands::open_diagnostics_location,
            commands::suggested_diagnostics_file_name,
            commands::export_diagnostics,
            commands::list_tools,
            commands::detect_tools,
            commands::revalidate_tool,
            commands::add_tool,
            commands::update_tool,
            commands::remove_tool,
            commands::set_default_tool,
            commands::resolve_tool_command,
            commands::list_tasks,
            commands::get_task,
            commands::create_task,
            commands::update_task,
            commands::set_task_status,
            commands::delete_task,
            commands::task_stats,
            commands::global_search,
            commands::list_workspace_sessions,
            commands::last_workspace_session,
            commands::create_workspace_session,
            commands::update_workspace_session,
            commands::delete_workspace_session,
            commands::restore_workspace_session,
            commands::list_project_tools,
            commands::list_projects_for_tool,
            commands::add_project_tool,
            commands::remove_project_tool,
            commands::list_sessions,
            commands::get_session,
            commands::create_session,
            commands::rename_session,
            commands::set_session_status,
            commands::touch_session,
            commands::delete_session_scoped,
            commands::session_capabilities,
            commands::list_native_sessions,
            commands::sync_native_sessions,
            commands::create_native_session,
            commands::restore_native_session,
            commands::rename_native_session,
        ])
        .run(tauri::generate_context!())
        .expect("启动 VibeAcross 应用时发生错误");
}
