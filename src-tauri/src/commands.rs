use crate::backup::{BackupInfo, RestoreInfo};
use crate::db::Database;
use crate::error::AppError;
use crate::health::{self, ProjectHealth};
use crate::launch::{self, LaunchGuard, LaunchResult, SystemLauncher};
use crate::models::{
    AppSettings, CreateProjectInput, DiagnosticsContent, DiagnosticsInfo, ImportProjectInput,
    Project, StorageInfo,
};
use crate::native::{
    self, DeleteOutcome, DeleteScope, NativeBackend, NativeCreateInput, NativeCreateOutcome,
    NativeSessionInfo, RenameOutcome, SessionCapabilities, SystemNativeBackend,
};
use crate::project_tools::{self, ProjectTool, ProjectToolInput};
use crate::search::{self, SearchResults};
use crate::sessions::{self, Session, SessionInput, SessionQuery, SessionStatus};
use crate::shell;
use crate::tasks::{self, Task, TaskInput, TaskQuery, TaskStats, TaskStatus};
use crate::tools::detect::SystemDetector;
use crate::tools::model::{ToolConfigInput, ToolState};
use crate::tools::service as tools;
use crate::workspace::{self, WorkspaceSession, WorkspaceSessionInput};
use crate::{projects, settings};
use std::path::Path;
use tauri::{Manager, State};

/// 后台（`spawn_blocking`）任务异常终止（如 panic）时的统一错误。
fn join_error(error: tauri::Error) -> AppError {
    AppError::new("TASK_JOIN_FAILED", format!("后台任务执行失败：{error}"))
}

// ---------------------------------------------------------------------------
// 执行模型分级（B1）：
//  - A 类（纯数据库 / 短文件元数据）：函数体保持同步，标记 `#[tauri::command(async)]`
//    在独立阻塞线程池执行，释放主线程；不拆锁、不做锁外重构。
//  - B 类（外部进程 / HTTP / 目录扫描 / 磁盘替换）：`async fn` + `spawn_blocking`；
//    有写回的命令按 `prepare（锁内）→ execute（无锁）→ commit（锁内）` 三段执行，
//    写回前比对基线，过期返回 `CONFLICT_STALE` 且不覆盖新值。
// ---------------------------------------------------------------------------

// ------------------------------ A 类命令 ------------------------------

#[tauri::command(async)]
pub fn get_workspace_snapshot(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<crate::snapshot::WorkspaceSnapshot, AppError> {
    let __started = std::time::Instant::now();
    let __result: Result<crate::snapshot::WorkspaceSnapshot, AppError> =
        (|| -> Result<crate::snapshot::WorkspaceSnapshot, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("get_workspace_snapshot"),
            )?;
            let conn = db.conn()?;
            crate::snapshot::get_snapshot(&conn)
        })();
    crate::native::diagnostics::log_command(
        "get_workspace_snapshot",
        __started.elapsed(),
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn list_projects(
    window: tauri::WebviewWindow,
    db: State<Database>,
    sort: Option<String>,
) -> Result<Vec<Project>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<Project>, AppError> = (|| -> Result<Vec<Project>, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("list_projects"))?;

        let conn = db.conn()?;
        projects::list_projects(&conn, sort.as_deref().unwrap_or("recent"))
    })();
    crate::native::diagnostics::log_command("list_projects", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "list_projects", &__result);
    __result
}

#[tauri::command(async)]
pub fn get_project(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_project"))?;

        let conn = db.conn()?;
        projects::get_project(&conn, &id)
    })();
    crate::native::diagnostics::log_command("get_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "get_project", &__result);
    __result
}

#[tauri::command(async)]
pub fn create_project(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: CreateProjectInput,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("create_project"))?;

        let conn = db.conn()?;
        projects::create_project(&conn, &input.name, &input.location)
    })();
    crate::native::diagnostics::log_command("create_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "create_project", &__result);
    __result
}

#[tauri::command(async)]
pub fn import_project(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: ImportProjectInput,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("import_project"))?;

        let conn = db.conn()?;
        projects::import_project(&conn, &input.path, input.name)
    })();
    crate::native::diagnostics::log_command("import_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "import_project", &__result);
    __result
}

#[tauri::command(async)]
pub fn rename_project(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    name: String,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("rename_project"))?;

        let conn = db.conn()?;
        projects::rename_project(&conn, &id, &name)
    })();
    crate::native::diagnostics::log_command("rename_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "rename_project", &__result);
    __result
}

#[tauri::command(async)]
pub fn update_project_description(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    description: Option<String>,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("update_project_description"),
        )?;

        let conn = db.conn()?;
        projects::update_description(&conn, &id, description)
    })();
    crate::native::diagnostics::log_command(
        "update_project_description",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "update_project_description",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn set_project_favorite(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    is_favorite: bool,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("set_project_favorite"))?;

        let conn = db.conn()?;
        projects::set_favorite(&conn, &id, is_favorite)
    })();
    crate::native::diagnostics::log_command("set_project_favorite", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "set_project_favorite",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn touch_project_opened(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("touch_project_opened"))?;

        let conn = db.conn()?;
        projects::touch_opened(&conn, &id)
    })();
    crate::native::diagnostics::log_command("touch_project_opened", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "touch_project_opened",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn relocate_project(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    path: String,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("relocate_project"))?;

        let conn = db.conn()?;
        projects::relocate_project(&conn, &id, &path)
    })();
    crate::native::diagnostics::log_command("relocate_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "relocate_project", &__result);
    __result
}

#[tauri::command(async)]
pub fn set_project_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    project_id: String,
    tool_id: Option<String>,
) -> Result<Project, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Project, AppError> = (|| -> Result<Project, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("set_project_tool"))?;

        let conn = db.conn()?;
        launch::set_project_tool(
            &conn,
            &project_id,
            tool_id.as_deref(),
            &SystemDetector::new(),
        )
    })();
    crate::native::diagnostics::log_command("set_project_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "set_project_tool", &__result);
    __result
}

#[tauri::command(async)]
pub fn get_settings(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<AppSettings, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<AppSettings, AppError> = (|| -> Result<AppSettings, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_settings"))?;

        let conn = db.conn()?;
        settings::get_settings(&conn)
    })();
    crate::native::diagnostics::log_command("get_settings", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "get_settings", &__result);
    __result
}

#[tauri::command(async)]
pub fn update_settings(
    window: tauri::WebviewWindow,
    db: State<Database>,
    settings_input: AppSettings,
) -> Result<AppSettings, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<AppSettings, AppError> = (|| -> Result<AppSettings, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("update_settings"))?;

        let conn = db.conn()?;
        crate::caller::ensure_update_settings_label(window.label(), &conn, &settings_input)?;
        settings::update_settings(&conn, settings_input)
    })();
    crate::native::diagnostics::log_command("update_settings", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "update_settings", &__result);
    __result
}

#[tauri::command(async)]
pub fn get_storage_info(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    db: State<Database>,
) -> Result<StorageInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<StorageInfo, AppError> = (|| -> Result<StorageInfo, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_storage_info"))?;

        let app_data_dir = app
            .path()
            .app_data_dir()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();

        Ok(StorageInfo {
            database_path: db.path().to_string_lossy().into_owned(),
            app_data_dir,
        })
    })();
    crate::native::diagnostics::log_command("get_storage_info", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "get_storage_info", &__result);
    __result
}

/// 建议的备份文件名（可识别 + 专用扩展名），供前端文件对话框默认使用。
#[tauri::command]
pub fn suggested_backup_file_name(window: tauri::WebviewWindow) -> Result<String, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<String, AppError> = (|| -> Result<String, AppError> {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("suggested_backup_file_name"),
        )?;
        Ok(crate::backup::suggested_file_name())
    })();
    crate::native::diagnostics::log_command(
        "suggested_backup_file_name",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "suggested_backup_file_name",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn get_diagnostics_info(window: tauri::WebviewWindow) -> Result<DiagnosticsInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<DiagnosticsInfo, AppError> = (|| -> Result<DiagnosticsInfo, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_diagnostics_info"))?;
        let state = crate::native::diagnostics::log_state();
        Ok(DiagnosticsInfo {
            path: state.path.to_string_lossy().into_owned(),
            exists: state.exists,
            size_bytes: state.size_bytes,
        })
    })();
    crate::native::diagnostics::log_command("get_diagnostics_info", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "get_diagnostics_info",
        &__result,
    );
    __result
}

/// 建议的诊断日志导出文件名，供前端「另存为」对话框默认使用。
#[tauri::command]
pub fn suggested_diagnostics_file_name(window: tauri::WebviewWindow) -> Result<String, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<String, AppError> = (|| -> Result<String, AppError> {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("suggested_diagnostics_file_name"),
        )?;
        Ok(crate::native::diagnostics::suggested_file_name())
    })();
    crate::native::diagnostics::log_command(
        "suggested_diagnostics_file_name",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "suggested_diagnostics_file_name",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn list_tools(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = (|| -> Result<ToolState, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("list_tools"))?;

        let conn = db.conn()?;
        tools::tool_state(&conn)
    })();
    crate::native::diagnostics::log_command("list_tools", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "list_tools", &__result);
    __result
}

#[tauri::command(async)]
pub fn remove_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = (|| -> Result<ToolState, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("remove_tool"))?;

        let conn = db.conn()?;
        tools::remove_tool(&conn, &id)?;
        // 清除指向已移除工具的项目关联，避免留下悬空引用。
        launch::clear_tool_references(&conn, &id)?;
        tools::tool_state(&conn)
    })();
    crate::native::diagnostics::log_command("remove_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "remove_tool", &__result);
    __result
}

#[tauri::command(async)]
pub fn set_default_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: Option<String>,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = (|| -> Result<ToolState, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("set_default_tool"))?;

        let conn = db.conn()?;
        tools::set_default_tool(&conn, id.as_deref())?;
        tools::tool_state(&conn)
    })();
    crate::native::diagnostics::log_command("set_default_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "set_default_tool", &__result);
    __result
}

#[tauri::command(async)]
pub fn list_tasks(
    window: tauri::WebviewWindow,
    db: State<Database>,
    query: Option<TaskQuery>,
) -> Result<Vec<Task>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<Task>, AppError> = (|| -> Result<Vec<Task>, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("list_tasks"))?;

        let conn = db.conn()?;
        tasks::list_tasks(&conn, &query.unwrap_or_default())
    })();
    crate::native::diagnostics::log_command("list_tasks", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "list_tasks", &__result);
    __result
}

#[tauri::command(async)]
pub fn get_task(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<Task, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Task, AppError> = (|| -> Result<Task, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_task"))?;

        let conn = db.conn()?;
        tasks::get_task(&conn, &id)
    })();
    crate::native::diagnostics::log_command("get_task", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "get_task", &__result);
    __result
}

#[tauri::command(async)]
pub fn create_task(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: TaskInput,
) -> Result<Task, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Task, AppError> = (|| -> Result<Task, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("create_task"))?;

        let conn = db.conn()?;
        tasks::create_task(&conn, input)
    })();
    crate::native::diagnostics::log_command("create_task", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "create_task", &__result);
    __result
}

#[tauri::command(async)]
pub fn update_task(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    input: TaskInput,
) -> Result<Task, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Task, AppError> = (|| -> Result<Task, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("update_task"))?;

        let conn = db.conn()?;
        tasks::update_task(&conn, &id, input)
    })();
    crate::native::diagnostics::log_command("update_task", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "update_task", &__result);
    __result
}

#[tauri::command(async)]
pub fn set_task_status(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    status: TaskStatus,
) -> Result<Task, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Task, AppError> = (|| -> Result<Task, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("set_task_status"))?;

        let conn = db.conn()?;
        tasks::set_task_status(&conn, &id, status)
    })();
    crate::native::diagnostics::log_command("set_task_status", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "set_task_status", &__result);
    __result
}

#[tauri::command(async)]
pub fn delete_task(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = (|| -> Result<(), AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("delete_task"))?;

        let conn = db.conn()?;
        tasks::delete_task(&conn, &id)?;
        Ok(())
    })();
    crate::native::diagnostics::log_command("delete_task", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "delete_task", &__result);
    __result
}

#[tauri::command(async)]
pub fn task_stats(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<TaskStats, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<TaskStats, AppError> = (|| -> Result<TaskStats, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("task_stats"))?;

        let conn = db.conn()?;
        tasks::task_stats(&conn)
    })();
    crate::native::diagnostics::log_command("task_stats", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "task_stats", &__result);
    __result
}

#[tauri::command(async)]
pub fn global_search(
    window: tauri::WebviewWindow,
    db: State<Database>,
    query: String,
    limit: Option<u32>,
) -> Result<SearchResults, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<SearchResults, AppError> = (|| -> Result<SearchResults, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("global_search"))?;

        let conn = db.conn()?;
        search::global_search(&conn, &query, limit)
    })();
    crate::native::diagnostics::log_command("global_search", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "global_search", &__result);
    __result
}

#[tauri::command(async)]
pub fn list_workspace_sessions(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<Vec<WorkspaceSession>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<WorkspaceSession>, AppError> =
        (|| -> Result<Vec<WorkspaceSession>, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("list_workspace_sessions"),
            )?;

            let conn = db.conn()?;
            workspace::list_sessions(&conn)
        })();
    crate::native::diagnostics::log_command(
        "list_workspace_sessions",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "list_workspace_sessions",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn last_workspace_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
) -> Result<Option<WorkspaceSession>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Option<WorkspaceSession>, AppError> =
        (|| -> Result<Option<WorkspaceSession>, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("last_workspace_session"),
            )?;

            let conn = db.conn()?;
            workspace::last_session(&conn)
        })();
    crate::native::diagnostics::log_command(
        "last_workspace_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "last_workspace_session",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn create_workspace_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: WorkspaceSessionInput,
) -> Result<WorkspaceSession, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<WorkspaceSession, AppError> =
        (|| -> Result<WorkspaceSession, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("create_workspace_session"),
            )?;

            let conn = db.conn()?;
            workspace::create_session(&conn, &SystemDetector::new(), input)
        })();
    crate::native::diagnostics::log_command(
        "create_workspace_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "create_workspace_session",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn update_workspace_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    input: WorkspaceSessionInput,
) -> Result<WorkspaceSession, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<WorkspaceSession, AppError> =
        (|| -> Result<WorkspaceSession, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("update_workspace_session"),
            )?;

            let conn = db.conn()?;
            workspace::update_session(&conn, &SystemDetector::new(), &id, input)
        })();
    crate::native::diagnostics::log_command(
        "update_workspace_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "update_workspace_session",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn delete_workspace_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = (|| -> Result<(), AppError> {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("delete_workspace_session"),
        )?;

        let conn = db.conn()?;
        workspace::delete_session(&conn, &id)?;
        Ok(())
    })();
    crate::native::diagnostics::log_command(
        "delete_workspace_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "delete_workspace_session",
        &__result,
    );
    __result
}

/// 某个项目关联的全部开发工具。
#[tauri::command(async)]
pub fn list_project_tools(
    window: tauri::WebviewWindow,
    db: State<Database>,
    project_id: String,
) -> Result<Vec<ProjectTool>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<ProjectTool>, AppError> =
        (|| -> Result<Vec<ProjectTool>, AppError> {
            crate::caller::ensure_caller(&window, crate::caller::policy_for("list_project_tools"))?;

            let conn = db.conn()?;
            project_tools::list_for_project(&conn, &project_id)
        })();
    crate::native::diagnostics::log_command("list_project_tools", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "list_project_tools",
        &__result,
    );
    __result
}

/// 某款工具关联的全部项目。
#[tauri::command(async)]
pub fn list_projects_for_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    tool_id: String,
) -> Result<Vec<ProjectTool>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<ProjectTool>, AppError> =
        (|| -> Result<Vec<ProjectTool>, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("list_projects_for_tool"),
            )?;

            let conn = db.conn()?;
            project_tools::list_for_tool(&conn, &tool_id)
        })();
    crate::native::diagnostics::log_command(
        "list_projects_for_tool",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "list_projects_for_tool",
        &__result,
    );
    __result
}

/// 建立（或返回已存在的）项目 × 工具关联。
///
/// 关联某款工具即让它成为该项目的当前工具：用户刚选中的工具就是接下来要用的工具。
#[tauri::command(async)]
pub fn add_project_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: ProjectToolInput,
) -> Result<ProjectTool, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ProjectTool, AppError> = (|| -> Result<ProjectTool, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("add_project_tool"))?;

        let conn = db.conn()?;
        let association = project_tools::ensure(&conn, &input.project_id, &input.tool_id)?;
        projects::set_default_tool(&conn, &input.project_id, Some(&input.tool_id))?;
        Ok(association)
    })();
    crate::native::diagnostics::log_command("add_project_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "add_project_tool", &__result);
    __result
}

/// 删除一条项目 × 工具关联；其下的会话记录随之删除。
#[tauri::command(async)]
pub fn remove_project_tool(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = (|| -> Result<(), AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("remove_project_tool"))?;

        let conn = db.conn()?;
        project_tools::remove(&conn, &id)
    })();
    crate::native::diagnostics::log_command("remove_project_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "remove_project_tool",
        &__result,
    );
    __result
}

/// 查询会话列表（可按项目 / 工具 / 状态过滤）。
#[tauri::command(async)]
pub fn list_sessions(
    window: tauri::WebviewWindow,
    db: State<Database>,
    query: Option<SessionQuery>,
) -> Result<Vec<Session>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<Session>, AppError> = (|| -> Result<Vec<Session>, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("list_sessions"))?;

        let conn = db.conn()?;
        sessions::list(&conn, &query.unwrap_or_default())
    })();
    crate::native::diagnostics::log_command("list_sessions", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "list_sessions", &__result);
    __result
}

#[tauri::command(async)]
pub fn get_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<Session, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Session, AppError> = (|| -> Result<Session, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("get_session"))?;

        let conn = db.conn()?;
        sessions::get(&conn, &id)
    })();
    crate::native::diagnostics::log_command("get_session", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "get_session", &__result);
    __result
}

#[tauri::command(async)]
pub fn create_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    input: SessionInput,
) -> Result<Session, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Session, AppError> = (|| -> Result<Session, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("create_session"))?;

        let conn = db.conn()?;
        sessions::create(&conn, input)
    })();
    crate::native::diagnostics::log_command("create_session", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "create_session", &__result);
    __result
}

#[tauri::command(async)]
pub fn rename_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    display_name: String,
) -> Result<Session, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Session, AppError> = (|| -> Result<Session, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("rename_session"))?;

        let conn = db.conn()?;
        sessions::rename(&conn, &id, &display_name)
    })();
    crate::native::diagnostics::log_command("rename_session", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "rename_session", &__result);
    __result
}

#[tauri::command(async)]
pub fn set_session_status(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
    status: SessionStatus,
) -> Result<Session, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Session, AppError> = (|| -> Result<Session, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("set_session_status"))?;

        let conn = db.conn()?;
        sessions::set_status(&conn, &id, status)
    })();
    crate::native::diagnostics::log_command("set_session_status", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "set_session_status",
        &__result,
    );
    __result
}

#[tauri::command(async)]
pub fn touch_session(
    window: tauri::WebviewWindow,
    db: State<Database>,
    id: String,
) -> Result<Session, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Session, AppError> = (|| -> Result<Session, AppError> {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("touch_session"))?;

        let conn = db.conn()?;
        sessions::touch(&conn, &id)
    })();
    crate::native::diagnostics::log_command("touch_session", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "touch_session", &__result);
    __result
}

/// 旧版仅本地删除兼容函数；不注册为 IPC、不在 `COMMAND_POLICIES` 中，前端必须使用带明确范围的命令。
/// 保留仅为兼容既有调用方与测试，不进入窗口来源校验；禁止重新注册（`tests/caller_policy.rs` 校验）。
#[allow(dead_code)]
#[tauri::command(async)]
pub fn delete_session(db: State<Database>, id: String) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __result: Result<(), AppError> = (|| -> Result<(), AppError> {
        let conn = db.conn()?;
        sessions::delete(&conn, &id)
    })();
    crate::native::diagnostics::log_command("delete_session", __started.elapsed(), &__result);
    __result
}

/// 某款工具的原生会话能力矩阵（支持 / 不支持 / 尚未核实）。
#[tauri::command(async)]
pub fn session_capabilities(
    window: tauri::WebviewWindow,
    tool_id: String,
) -> Result<SessionCapabilities, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<SessionCapabilities, AppError> =
        (|| -> Result<SessionCapabilities, AppError> {
            crate::caller::ensure_caller(
                &window,
                crate::caller::policy_for("session_capabilities"),
            )?;
            Ok(native::capabilities_for(&tool_id))
        })();
    crate::native::diagnostics::log_command("session_capabilities", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "session_capabilities",
        &__result,
    );
    __result
}

// ------------------------------ B 类命令 ------------------------------

/// 按需检查一个项目的健康状态（项目路径健康与默认工具启动能力分开返回）。
#[tauri::command]
pub async fn check_project_health(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    project_id: String,
    revalidate: Option<bool>,
) -> Result<ProjectHealth, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ProjectHealth, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("check_project_health"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<ProjectHealth, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let (project, revalidate_plan) = {
                let conn = db.conn()?;
                let project = projects::get_project(&conn, &project_id)?;
                let mut plan = None;
                if revalidate.unwrap_or(false) {
                    if let Some(tool_id) = project.default_tool_id.as_deref() {
                        match tools::prepare_revalidate(&conn, tool_id) {
                            Ok(prepared) => plan = Some(prepared),
                            Err(error)
                                if error.code == "TOOL_CONFIG_REQUIRED"
                                    || error.code == "TOOL_NOT_FOUND" => {}
                            Err(error) => return Err(error),
                        }
                    }
                }
                (project, plan)
            };
            // 路径健康检查（文件系统）在锁外执行。
            let path_status = health::inspect_path(Path::new(&project.path));
            if let Some(plan) = revalidate_plan {
                let probe = tools::execute_revalidate(&plan, &detector);
                let conn = db.conn()?;
                tools::commit_revalidate(&conn, &plan, probe)?;
            }
            let conn = db.conn()?;
            health::health_from_snapshot(&conn, &project, path_status)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("check_project_health", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "check_project_health",
        &__result,
    );
    __result
}

/// 移除项目记录；`delete_folder` 为真时先删磁盘目录再删记录（锁外删除目录）。
#[tauri::command]
pub async fn remove_project(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    delete_folder: Option<bool>,
) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("remove_project"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<(), AppError> {
            let db = app.state::<Database>();
            let delete_dir = delete_folder.unwrap_or(false);
            if delete_dir {
                let plan = {
                    let conn = db.conn()?;
                    projects::prepare_remove_project(&conn, &id, true)?
                };
                projects::execute_remove_project(&plan)?;
                let conn = db.conn()?;
                projects::commit_remove_project(&conn, &plan)
            } else {
                let conn = db.conn()?;
                projects::remove_project_with_scope(&conn, &id, false)
            }
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("remove_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "remove_project", &__result);
    __result
}

/// 在系统文件管理器中打开项目目录（仅接受项目 id，路径由后端读取并校验）。
#[tauri::command]
pub async fn open_project_dir(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("open_project_dir"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<(), AppError> {
            let path = {
                let db = app.state::<Database>();
                let conn = db.conn()?;
                projects::get_project(&conn, &id)?.path
            };
            shell::open_directory(Path::new(&path))
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("open_project_dir", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "open_project_dir", &__result);
    __result
}

/// 在指定项目目录中启动工具（锁外创建进程，成功后锁内写回默认工具与最近打开时间）。
#[tauri::command]
pub async fn launch_project(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    project_id: String,
    tool_id: Option<String>,
) -> Result<LaunchResult, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<LaunchResult, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("launch_project"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<LaunchResult, AppError> {
            let db = app.state::<Database>();
            let launcher = app.state::<SystemLauncher>();
            let guard = app.state::<LaunchGuard>();
            let plan = {
                let conn = db.conn()?;
                launch::prepare_launch(&conn, &project_id, tool_id.as_deref(), &[])?
            };
            let pid = launch::execute_launch(&plan, &*launcher, &guard)?;
            let conn = db.conn()?;
            launch::commit_launch(&conn, &plan, pid)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("launch_project", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "launch_project", &__result);
    __result
}

/// 创建一致性备份到用户选择的位置；目标已存在时需 `overwrite` 明确覆盖。
#[tauri::command]
pub async fn create_backup(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    target_path: String,
    overwrite: Option<bool>,
) -> Result<BackupInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<BackupInfo, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("create_backup"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<BackupInfo, AppError> {
            let db = app.state::<Database>();
            db.create_backup(Path::new(&target_path), overwrite.unwrap_or(false))
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("create_backup", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "create_backup", &__result);
    __result
}

/// 只读校验一个备份文件，返回其版本与数据规模（不改动任何数据）。
#[tauri::command]
pub async fn inspect_backup(
    window: tauri::WebviewWindow,
    path: String,
) -> Result<BackupInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<BackupInfo, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("inspect_backup"))?;

        tauri::async_runtime::spawn_blocking(move || {
            crate::backup::inspect_backup_file(Path::new(&path))
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("inspect_backup", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "inspect_backup", &__result);
    __result
}

/// 从所选备份文件受控恢复；恢复前会自动创建保护性备份。
#[tauri::command]
pub async fn restore_backup(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    source_path: String,
) -> Result<RestoreInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<RestoreInfo, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("restore_backup"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<RestoreInfo, AppError> {
            let db = app.state::<Database>();
            db.restore_from(Path::new(&source_path))
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("restore_backup", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "restore_backup", &__result);
    __result
}

/// 读取诊断日志正文，供设置页在应用内查看（最多返回末尾 256 KB）。
#[tauri::command]
pub async fn get_diagnostics_content(
    window: tauri::WebviewWindow,
) -> Result<DiagnosticsContent, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<DiagnosticsContent, AppError> = async move {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("get_diagnostics_content"),
        )?;
        const LIMIT: usize = 256 * 1024;
        let content = tauri::async_runtime::spawn_blocking(move || {
            let log = crate::native::diagnostics::read_tail(LIMIT);
            DiagnosticsContent {
                path: log.path.to_string_lossy().into_owned(),
                content: log.content,
                truncated: log.truncated,
                size_bytes: log.size_bytes,
            }
        })
        .await
        .unwrap_or_else(|_| DiagnosticsContent {
            path: String::new(),
            content: String::new(),
            truncated: false,
            size_bytes: 0,
        });
        Ok(content)
    }
    .await;
    crate::native::diagnostics::log_command(
        "get_diagnostics_content",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "get_diagnostics_content",
        &__result,
    );
    __result
}

/// 清空诊断日志（幂等）；返回清空后的状态。
#[tauri::command]
pub async fn clear_diagnostics(window: tauri::WebviewWindow) -> Result<DiagnosticsInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<DiagnosticsInfo, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("clear_diagnostics"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<DiagnosticsInfo, AppError> {
            crate::native::diagnostics::clear()?;
            let state = crate::native::diagnostics::log_state();
            Ok(DiagnosticsInfo {
                path: state.path.to_string_lossy().into_owned(),
                exists: state.exists,
                size_bytes: state.size_bytes,
            })
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("clear_diagnostics", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "clear_diagnostics", &__result);
    __result
}

/// 在系统文件管理器中定位诊断日志文件。
#[tauri::command]
pub async fn open_diagnostics_location(window: tauri::WebviewWindow) -> Result<(), AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<(), AppError> = async move {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("open_diagnostics_location"),
        )?;

        tauri::async_runtime::spawn_blocking(move || {
            crate::shell::reveal_in_explorer(&crate::native::diagnostics::log_path())
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "open_diagnostics_location",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "open_diagnostics_location",
        &__result,
    );
    __result
}

/// 导出诊断日志到用户选择的位置；目标已存在时需 `overwrite` 明确覆盖。
#[tauri::command]
pub async fn export_diagnostics(
    window: tauri::WebviewWindow,
    target_path: String,
    overwrite: Option<bool>,
) -> Result<DiagnosticsInfo, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<DiagnosticsInfo, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("export_diagnostics"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<DiagnosticsInfo, AppError> {
            let size = crate::native::diagnostics::export_to(
                Path::new(&target_path),
                overwrite.unwrap_or(false),
            )?;
            Ok(DiagnosticsInfo {
                path: target_path,
                exists: true,
                size_bytes: size,
            })
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("export_diagnostics", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "export_diagnostics",
        &__result,
    );
    __result
}

#[tauri::command]
pub async fn detect_tools(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    tool_id: Option<String>,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("detect_tools"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<ToolState, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let plan = {
                let conn = db.conn()?;
                tools::prepare_detect(&conn, tool_id.as_deref())?
            };
            // 探测（进程 / 文件系统 / 注册表）在锁外执行。
            let outcome = tools::execute_detect(&plan, &detector);
            let conn = db.conn()?;
            tools::commit_detect(&conn, &plan, &outcome)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("detect_tools", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "detect_tools", &__result);
    __result
}

/// 仅重新校验一条已保存的配置，不触发全量自动检测（不会产生重复条目）。
#[tauri::command]
pub async fn revalidate_tool(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("revalidate_tool"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<ToolState, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let plan = {
                let conn = db.conn()?;
                tools::prepare_revalidate(&conn, &id)?
            };
            let probe = tools::execute_revalidate(&plan, &detector);
            let conn = db.conn()?;
            tools::commit_revalidate(&conn, &plan, probe)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("revalidate_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "revalidate_tool", &__result);
    __result
}

#[tauri::command]
pub async fn add_tool(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    input: ToolConfigInput,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("add_tool"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<ToolState, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            // 配置探测（文件 / 版本查询）在锁外执行。
            let prepared = tools::prepare_new_tool(&detector, &input)?;
            let conn = db.conn()?;
            tools::commit_new_tool(&conn, &prepared)?;
            tools::tool_state(&conn)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("add_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "add_tool", &__result);
    __result
}

#[tauri::command]
pub async fn update_tool(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    input: ToolConfigInput,
) -> Result<ToolState, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<ToolState, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("update_tool"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<ToolState, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let base = {
                let conn = db.conn()?;
                tools::load_update_base(&conn, &id)?
            };
            let prepared = tools::prepare_update_tool(&detector, &base, &input)?;
            let conn = db.conn()?;
            tools::commit_update_tool(&conn, &base, &prepared)?;
            tools::tool_state(&conn)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("update_tool", __started.elapsed(), &__result);
    crate::events::emit_command_event(&__event_app, &__event_label, "update_tool", &__result);
    __result
}

#[tauri::command]
pub async fn resolve_tool_command(
    window: tauri::WebviewWindow,
    command: String,
) -> Result<Option<String>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Option<String>, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("resolve_tool_command"))?;
        Ok(tauri::async_runtime::spawn_blocking(move || {
            tools::resolve_command(&SystemDetector::new(), &command)
        })
        .await
        .unwrap_or(None))
    }
    .await;
    crate::native::diagnostics::log_command("resolve_tool_command", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "resolve_tool_command",
        &__result,
    );
    __result
}

/// 恢复工作上下文：重新启动所选工具并打开项目目录（锁外启动进程，锁内写回恢复状态）。
#[tauri::command]
pub async fn restore_workspace_session(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    tool_id: Option<String>,
) -> Result<LaunchResult, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<LaunchResult, AppError> = async move {
        crate::caller::ensure_caller(
            &window,
            crate::caller::policy_for("restore_workspace_session"),
        )?;

        tauri::async_runtime::spawn_blocking(move || -> Result<LaunchResult, AppError> {
            let db = app.state::<Database>();
            let launcher = app.state::<SystemLauncher>();
            let guard = app.state::<LaunchGuard>();
            let detector = SystemDetector::new();

            let (plan, launch_plan) = {
                let conn = db.conn()?;
                let plan = workspace::prepare_restore(&conn, &detector, &id, tool_id.as_deref())?;
                match launch::prepare_launch(&conn, &plan.project_id, plan.tool_id.as_deref(), &[])
                {
                    Ok(launch_plan) => (plan, launch_plan),
                    Err(error) => {
                        workspace::record_restore_failure(&conn, &plan.session_id, &error)?;
                        return Err(error);
                    }
                }
            };
            let pid = match launch::execute_launch(&launch_plan, &*launcher, &guard) {
                Ok(pid) => pid,
                Err(error) => {
                    let conn = db.conn()?;
                    workspace::record_restore_failure(&conn, &plan.session_id, &error)?;
                    return Err(error);
                }
            };
            let conn = db.conn()?;
            let mut result = launch::commit_launch(&conn, &launch_plan, pid)?;
            workspace::record_restore_success(&conn, &plan, &mut result)?;
            Ok(result)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "restore_workspace_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "restore_workspace_session",
        &__result,
    );
    __result
}

/// 按选定范围删除会话（仅本地 / 仅原生 / 两者）。
///
/// 范围与执行顺序全部由后端协调：`local` 只清理本地记录、绝不调用原生删除；
/// `native` 只删除原生会话、保留本地记录并标记为原生会话已删除；`both` 必须先成功
/// 删除原生会话再清理本地记录。工具不支持 / 未核实原生删除时如实报错，绝不伪造能力
/// 或静默降级；原生成功但本地清理失败时返回带诊断原因的部分成功结果，供前端提示重试。
#[tauri::command]
pub async fn delete_session_scoped(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    scope: DeleteScope,
) -> Result<DeleteOutcome, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<DeleteOutcome, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("delete_session_scoped"))?;
        crate::caller::ensure_delete_scope_label(window.label(), scope)?;

        tauri::async_runtime::spawn_blocking(move || -> Result<DeleteOutcome, AppError> {
            let db = app.state::<Database>();
            let backend = SystemNativeBackend::new();
            let detector = SystemDetector::new();
            if scope == DeleteScope::Local {
                let conn = db.conn()?;
                return native::delete_session(&conn, &backend, &detector, &id, scope);
            }
            let plan = {
                let conn = db.conn()?;
                native::prepare_delete(&conn, &detector, &id, scope)?
            };
            let native_outcome = native::execute_delete(&plan, &backend)?;
            let conn = db.conn()?;
            native::commit_delete(&conn, &plan, native_outcome)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "delete_session_scoped",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "delete_session_scoped",
        &__result,
    );
    __result
}

/// 枚举某项目在某工具下的原生历史会话（只读，不写入记录；锁外读取工具数据源）。
#[tauri::command]
pub async fn list_native_sessions(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    project_id: String,
    tool_id: String,
) -> Result<Vec<NativeSessionInfo>, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<Vec<NativeSessionInfo>, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("list_native_sessions"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<Vec<NativeSessionInfo>, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let plan = {
                let conn = db.conn()?;
                native::prepare_list(&conn, &detector, &project_id, &tool_id)?
            };
            let backend = SystemNativeBackend::new();
            let listing = native::execute_list(&plan, &backend)?;
            Ok(listing.items)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("list_native_sessions", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "list_native_sessions",
        &__result,
    );
    __result
}

/// 将工具中的原生会话导入本地记录（幂等）；返回数据源状态与同步后的本地会话列表。
#[tauri::command]
pub async fn sync_native_sessions(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    project_id: String,
    tool_id: String,
) -> Result<native::SyncOutcome, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<native::SyncOutcome, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("sync_native_sessions"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<native::SyncOutcome, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let plan = {
                let conn = db.conn()?;
                native::prepare_sync(&conn, &detector, &project_id, &tool_id)?
            };
            let backend = SystemNativeBackend::new();
            let listing = native::execute_sync(&plan, &backend)?;
            let conn = db.conn()?;
            native::commit_sync(&conn, &plan, listing)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command("sync_native_sessions", __started.elapsed(), &__result);
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "sync_native_sessions",
        &__result,
    );
    __result
}

/// 在指定项目目录下创建真实原生会话，并（默认）立即在工具中打开。
#[tauri::command]
pub async fn create_native_session(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    input: NativeCreateInput,
) -> Result<NativeCreateOutcome, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<NativeCreateOutcome, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("create_native_session"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<NativeCreateOutcome, AppError> {
            let db = app.state::<Database>();
            let launcher = app.state::<SystemLauncher>();
            let guard = app.state::<LaunchGuard>();
            let detector = SystemDetector::new();
            let backend = SystemNativeBackend::new();

            let plan = {
                let conn = db.conn()?;
                native::prepare_create(&conn, &detector, &input)?
            };
            let native_info = native::execute_create(&plan, &backend)?;

            let session = {
                let conn = db.conn()?;
                match native::persist_created(&conn, &plan, &native_info) {
                    Ok(session) => session,
                    Err(error) => {
                        // 先释放数据库锁，再执行补偿删除（外部动作）。
                        drop(conn);
                        native::compensate_created(&plan, &backend, &native_info.native_id);
                        return Err(native::persist_failure(&native_info, &error));
                    }
                }
            };

            let (launch_result, launch_error) = if plan.launch {
                match backend.create_launch_args(&plan.ctx, &native_info.native_id) {
                    Err(error) => (None, Some(error)),
                    Ok(args) => {
                        let prepared = {
                            let conn = db.conn()?;
                            launch::prepare_launch(
                                &conn,
                                &plan.project_id,
                                Some(&plan.tool_id),
                                &args,
                            )
                        };
                        match prepared {
                            Err(error) => (None, Some(error)),
                            Ok(launch_plan) => {
                                match launch::execute_launch(&launch_plan, &*launcher, &guard) {
                                    Err(error) => (None, Some(error)),
                                    Ok(pid) => {
                                        let conn = db.conn()?;
                                        match launch::commit_launch(&conn, &launch_plan, pid) {
                                            Ok(result) => {
                                                let _ = sessions::touch(&conn, &session.id);
                                                (Some(result), None)
                                            }
                                            Err(error) => (None, Some(error)),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                (None, None)
            };

            Ok(NativeCreateOutcome {
                session,
                native: native_info,
                launch: launch_result,
                launch_error,
            })
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "create_native_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "create_native_session",
        &__result,
    );
    __result
}

/// 恢复某条本地会话对应的原生会话；缺失时如实报错，绝不静默新建。
#[tauri::command]
pub async fn restore_native_session(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
) -> Result<LaunchResult, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<LaunchResult, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("restore_native_session"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<LaunchResult, AppError> {
            let db = app.state::<Database>();
            let launcher = app.state::<SystemLauncher>();
            let guard = app.state::<LaunchGuard>();
            let detector = SystemDetector::new();
            let backend = SystemNativeBackend::new();

            let plan = {
                let conn = db.conn()?;
                native::prepare_restore(&conn, &detector, &id)?
            };
            let args = native::execute_restore(&plan, &backend)?;
            let launch_plan = {
                let conn = db.conn()?;
                launch::prepare_launch(&conn, &plan.project_id, Some(&plan.tool_id), &args)?
            };
            let pid = launch::execute_launch(&launch_plan, &*launcher, &guard)?;
            let conn = db.conn()?;
            let mut result = launch::commit_launch(&conn, &launch_plan, pid)?;
            native::record_restore_use(&conn, &plan.session_id, &mut result)?;
            Ok(result)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "restore_native_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "restore_native_session",
        &__result,
    );
    __result
}

/// 重命名会话；`sync_native` 为真时同时修改原生标题（不支持则如实报错）。
#[tauri::command]
pub async fn rename_native_session(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    display_name: String,
    sync_native: bool,
) -> Result<RenameOutcome, AppError> {
    let __started = std::time::Instant::now();
    let __event_app = window.app_handle().clone();
    let __event_label = window.label().to_string();
    let __result: Result<RenameOutcome, AppError> = async move {
        crate::caller::ensure_caller(&window, crate::caller::policy_for("rename_native_session"))?;

        tauri::async_runtime::spawn_blocking(move || -> Result<RenameOutcome, AppError> {
            let db = app.state::<Database>();
            let detector = SystemDetector::new();
            let backend = SystemNativeBackend::new();
            let plan = {
                let conn = db.conn()?;
                native::prepare_rename(&conn, &detector, &id, &display_name, sync_native)?
            };
            let native_renamed = native::execute_rename(&plan, &backend)?;
            let conn = db.conn()?;
            native::commit_rename(&conn, &plan, native_renamed)
        })
        .await
        .map_err(join_error)?
    }
    .await;
    crate::native::diagnostics::log_command(
        "rename_native_session",
        __started.elapsed(),
        &__result,
    );
    crate::events::emit_command_event(
        &__event_app,
        &__event_label,
        "rename_native_session",
        &__result,
    );
    __result
}
