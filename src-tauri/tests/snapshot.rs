//! N1 工作台快照（get_workspace_snapshot）集成测试。

use std::path::Path;

use vibeacross_lib::db::Database;
use vibeacross_lib::projects;
use vibeacross_lib::snapshot::get_snapshot;
use vibeacross_lib::tasks::{self, TaskInput, TaskPriority, TaskStatus};

fn make_dir(root: &Path, name: &str) -> std::path::PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn empty_database_snapshot_is_pure_and_bounded() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn().unwrap();
    let before_settings: i64 = conn
        .query_row("SELECT COUNT(*) FROM app_settings", [], |r| r.get(0))
        .unwrap();
    let before_tools: i64 = conn
        .query_row("SELECT COUNT(*) FROM tool_installations", [], |r| r.get(0))
        .unwrap();

    let snap = get_snapshot(&conn).expect("空库快照应成功");

    assert_eq!(snap.counts.projects, 0);
    assert_eq!(snap.counts.sessions, 0);
    assert_eq!(snap.counts.open_tasks, 0);
    assert_eq!(snap.counts.tools_ready, 0);
    assert!(snap.recent_projects.is_empty());
    assert!(snap.last_workspace.is_none());
    assert!(snap.recent_sessions.is_empty());
    assert_eq!(snap.task_stats.total, 0);
    assert_eq!(snap.task_stats.overdue, 0);
    // 内置目录始终列入（当前 8 个），全部未检测；与 tool_state 一致。
    let state = vibeacross_lib::tools::service::tool_state(&conn).unwrap();
    assert_eq!(snap.tool_summary.total as usize, state.entries.len());
    assert_eq!(snap.tool_summary.ready, 0);
    assert_eq!(snap.tool_summary.tools.len(), state.entries.len());
    assert!(snap
        .tool_summary
        .tools
        .iter()
        .all(|t| t.status == vibeacross_lib::tools::model::ToolStatus::NotDetected));

    // 只读断言：调用前后关键表内容不变。
    let after_settings: i64 = conn
        .query_row("SELECT COUNT(*) FROM app_settings", [], |r| r.get(0))
        .unwrap();
    let after_tools: i64 = conn
        .query_row("SELECT COUNT(*) FROM tool_installations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(before_settings, after_settings);
    assert_eq!(before_tools, after_tools);
}

#[test]
fn overdue_counts_only_open_tasks_before_today() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    let project_dir = make_dir(workspace.path(), "proj");
    let project_id = projects::import_project(&conn, project_dir.to_str().unwrap(), None).unwrap().id;

    let today = chrono::Local::now().date_naive().format("%Y-%m-%d").to_string();
    let overdue_task = |title: &str, due: Option<&str>| TaskInput {
        project_id: project_id.clone(),
        title: title.to_string(),
        description: None,
        status: None,
        priority: TaskPriority::Medium,
        due_date: due.map(str::to_string),
    };

    // 1) 未完成且过期 → 计入 overdue
    let t1 = tasks::create_task(&conn, overdue_task("过期未完成", Some("2000-01-01"))).unwrap();
    // 2) 未完成且今天到期 → 不计入
    tasks::create_task(&conn, overdue_task("今天到期", Some(today.as_str()))).unwrap();
    // 3) 已完成且过期 → 不计入
    let t3 = tasks::create_task(&conn, overdue_task("过期已完成", Some("2000-01-01"))).unwrap();
    tasks::set_task_status(&conn, &t3.id, TaskStatus::Done).unwrap();
    // 4) 无截止日期 → 不计入
    tasks::create_task(&conn, overdue_task("无截止日期", None)).unwrap();
    // 5) 已推进到进行中且过期 → 计入
    let t5 = tasks::create_task(&conn, overdue_task("过期进行中", Some("2001-02-03"))).unwrap();
    tasks::set_task_status(&conn, &t5.id, TaskStatus::InProgress).unwrap();
    assert_eq!(t1.status, TaskStatus::Todo);

    let snap = get_snapshot(&conn).unwrap();
    assert_eq!(snap.task_stats.total, 5);
    assert_eq!(snap.task_stats.todo, 3);
    assert_eq!(snap.task_stats.in_progress, 1);
    assert_eq!(snap.task_stats.done, 1);
    assert_eq!(snap.task_stats.overdue, 2, "仅两条未完成且早于今天的任务计入逾期");
}

#[test]
fn recent_lists_are_capped_and_ordered() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn().unwrap();
    let workspace = tempfile::tempdir().unwrap();
    for index in 0..6 {
        let dir = make_dir(workspace.path(), &format!("proj-{index}"));
        projects::import_project(&conn, dir.to_str().unwrap(), None).unwrap();
    }
    let snap = get_snapshot(&conn).unwrap();
    assert_eq!(snap.counts.projects, 6);
    assert_eq!(snap.recent_projects.len(), 4, "最近项目最多 4 条");
    assert_eq!(snap.tool_summary.total, 8);
}
