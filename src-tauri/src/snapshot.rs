//! 工作台首屏聚合快照（N1）。
//!
//! 约束（见 `docs/2.0.0-stage1-接口契约-N1-N2-N3.md` §2）：
//! - 纯数据库只读：同一连接上的只读事务内完成全部 SELECT，结束后释放；
//! - 不调用 `Detector`、不启动进程、不访问文件系统（含 `is_dir`/`metadata`）、不做任何写操作；
//! - `tool_state` 为纯读实现（B3 后），不会触发 `sanitize_default`。

use serde::Serialize;

use crate::error::AppError;
use crate::sessions::SessionStatus;
use crate::tools::model::{RestoreLevel, ToolStatus};
use rusqlite::{Connection, OptionalExtension};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotCounts {
    pub projects: i64,
    pub sessions: i64,
    pub open_tasks: i64,
    pub tools_ready: i64,
}

/// 最近项目：仅数据库列，不含路径存在性等 stat 派生字段。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotProject {
    pub id: String,
    pub name: String,
    pub path: String,
    pub description: Option<String>,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_opened_at: Option<String>,
    pub default_tool_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotLastWorkspace {
    pub id: String,
    pub label: Option<String>,
    pub project_id: String,
    pub project_name: Option<String>,
    pub project_exists: bool,
    pub tool_id: Option<String>,
    pub tool_name: Option<String>,
    pub tool_available: bool,
    pub task_id: Option<String>,
    pub task_title: Option<String>,
    pub restore_level: RestoreLevel,
    pub last_used_at: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotTaskStats {
    pub todo: i64,
    pub in_progress: i64,
    pub done: i64,
    pub total: i64,
    pub overdue: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotSession {
    pub id: String,
    pub project_tool_id: String,
    pub project_id: String,
    pub tool_id: String,
    pub project_name: Option<String>,
    pub tool_name: Option<String>,
    pub display_name: String,
    pub native_session_id: Option<String>,
    pub working_directory: Option<String>,
    pub status: SessionStatus,
    pub created_at: String,
    pub updated_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotTool {
    pub tool_id: String,
    pub name: String,
    pub status: ToolStatus,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotToolSummary {
    pub total: i64,
    pub ready: i64,
    pub default_tool_id: Option<String>,
    pub default_tool_name: Option<String>,
    pub last_detection_at: Option<String>,
    pub tools: Vec<SnapshotTool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub generated_at: String,
    pub counts: SnapshotCounts,
    pub recent_projects: Vec<SnapshotProject>,
    pub last_workspace: Option<SnapshotLastWorkspace>,
    pub task_stats: SnapshotTaskStats,
    pub recent_sessions: Vec<SnapshotSession>,
    pub tool_summary: SnapshotToolSummary,
}

/// 在调用方已持有的连接锁内执行快照读取；全程只读。
pub fn get_snapshot(conn: &Connection) -> Result<WorkspaceSnapshot, AppError> {
    // 只读事务：BEGIN DEFERRED；第一条 SELECT 建立读快照，全部 SELECT 看到同一时间点。
    let tx = conn.unchecked_transaction()?;

    let counts = tx.query_row(
        "SELECT
            (SELECT COUNT(*) FROM projects),
            (SELECT COUNT(*) FROM sessions),
            (SELECT COUNT(*) FROM tasks WHERE status <> 'done'),
            (SELECT COUNT(*) FROM tool_installations WHERE status = 'detected')",
        [],
        |row| {
            Ok(SnapshotCounts {
                projects: row.get(0)?,
                sessions: row.get(1)?,
                open_tasks: row.get(2)?,
                tools_ready: row.get(3)?,
            })
        },
    )?;

    let recent_projects = {
        let mut stmt = tx.prepare(
            "SELECT id, name, path, description, is_favorite, created_at, updated_at,
                    last_opened_at, default_tool_id
             FROM projects
             ORDER BY (last_opened_at IS NULL) ASC, last_opened_at DESC, created_at DESC
             LIMIT 4",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SnapshotProject {
                id: row.get("id")?,
                name: row.get("name")?,
                path: row.get("path")?,
                description: row.get("description")?,
                is_favorite: row.get::<_, i64>("is_favorite")? != 0,
                created_at: row.get("created_at")?,
                updated_at: row.get("updated_at")?,
                last_opened_at: row.get("last_opened_at")?,
                default_tool_id: row.get("default_tool_id")?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let last_workspace = tx
        .query_row(
            "SELECT w.id, w.label, w.project_id, p.name AS project_name,
                    CASE WHEN p.id IS NULL THEN 0 ELSE 1 END AS project_exists,
                    w.tool_id, t.name AS tool_name,
                    CASE WHEN w.tool_id IS NOT NULL AND t.id IS NOT NULL AND t.status = 'detected'
                         THEN 1 ELSE 0 END AS tool_available,
                    w.task_id, k.title AS task_title,
                    w.restore_level, w.last_used_at, w.updated_at
             FROM workspace_sessions w
             LEFT JOIN projects p ON p.id = w.project_id
             LEFT JOIN tool_installations t ON t.id = w.tool_id
             LEFT JOIN tasks k ON k.id = w.task_id
             ORDER BY w.last_used_at IS NULL ASC, w.last_used_at DESC,
                      w.updated_at DESC, w.id ASC
             LIMIT 1",
            [],
            |row| {
                Ok(SnapshotLastWorkspace {
                    id: row.get("id")?,
                    label: row.get("label")?,
                    project_id: row.get("project_id")?,
                    project_name: row.get("project_name")?,
                    project_exists: row.get::<_, i64>("project_exists")? != 0,
                    tool_id: row.get("tool_id")?,
                    tool_name: row.get("tool_name")?,
                    tool_available: row.get::<_, i64>("tool_available")? != 0,
                    task_id: row.get("task_id")?,
                    task_title: row.get("task_title")?,
                    restore_level: row.get("restore_level")?,
                    last_used_at: row.get("last_used_at")?,
                    updated_at: row.get("updated_at")?,
                })
            },
        )
        .optional()?;

    let task_stats = tx.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN status = 'todo' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'inProgress' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'done' THEN 1 ELSE 0 END), 0),
            COUNT(*),
            COALESCE(SUM(CASE
                WHEN due_date IS NOT NULL
                 AND due_date < date('now','localtime')
                 AND status <> 'done'
                THEN 1 ELSE 0 END), 0)
         FROM tasks",
        [],
        |row| {
            Ok(SnapshotTaskStats {
                todo: row.get(0)?,
                in_progress: row.get(1)?,
                done: row.get(2)?,
                total: row.get(3)?,
                overdue: row.get(4)?,
            })
        },
    )?;

    let recent_sessions = {
        let mut stmt = tx.prepare(
            "SELECT s.id, s.project_tool_id, pt.project_id, pt.tool_id,
                    p.name AS project_name, t.name AS tool_name,
                    s.display_name, s.native_session_id, s.working_directory, s.status,
                    s.created_at, s.updated_at, s.last_used_at
             FROM sessions s
             JOIN project_tools pt ON pt.id = s.project_tool_id
             LEFT JOIN projects p ON p.id = pt.project_id
             LEFT JOIN tool_installations t ON t.id = pt.tool_id
             ORDER BY s.updated_at DESC, s.id ASC
             LIMIT 6",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SnapshotSession {
                id: row.get("id")?,
                project_tool_id: row.get("project_tool_id")?,
                project_id: row.get("project_id")?,
                tool_id: row.get("tool_id")?,
                project_name: row.get("project_name")?,
                tool_name: row.get("tool_name")?,
                display_name: row.get("display_name")?,
                native_session_id: row.get("native_session_id")?,
                working_directory: row.get("working_directory")?,
                status: row.get("status")?,
                created_at: row.get("created_at")?,
                updated_at: row.get("updated_at")?,
                last_used_at: row.get("last_used_at")?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    // B3 之后 tool_state 为纯读实现；不调用 sanitize_default。
    let state = crate::tools::service::tool_state(&tx)?;
    let default_entry = state
        .entries
        .iter()
        .find(|entry| entry.is_default && entry.status == ToolStatus::Detected);
    let tool_summary = SnapshotToolSummary {
        total: state.entries.len() as i64,
        ready: state
            .entries
            .iter()
            .filter(|entry| entry.status == ToolStatus::Detected)
            .count() as i64,
        default_tool_id: default_entry.map(|entry| entry.tool_id.clone()),
        default_tool_name: default_entry.map(|entry| entry.name.clone()),
        last_detection_at: state.last_detection_at.clone(),
        tools: state
            .entries
            .iter()
            .map(|entry| SnapshotTool {
                tool_id: entry.tool_id.clone(),
                name: entry.name.clone(),
                status: entry.status,
            })
            .collect(),
    };

    // 只读事务提交结束，随后释放连接锁（锁由调用方持有）。
    tx.commit()?;

    Ok(WorkspaceSnapshot {
        generated_at: crate::now_iso(),
        counts,
        recent_projects,
        last_workspace,
        task_stats,
        recent_sessions,
        tool_summary,
    })
}
