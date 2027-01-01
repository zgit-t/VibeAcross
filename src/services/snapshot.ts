/**
 * 工作台首屏聚合快照（N1 `get_workspace_snapshot`）。
 *
 * 后端为纯数据库只读：同一只读事务内完成全部查询，不调用检测器、不访问文件系统、
 * 不做任何写入。字段与 `src-tauri/src/snapshot.rs` 的 `WorkspaceSnapshot` 一一对应
 * （`serde(rename_all = "camelCase")`）。
 */
import { invoke } from "@tauri-apps/api/core";
import type { AiSessionStatus, RestoreLevel, ToolStatus } from "../types/domain";

export interface SnapshotCounts {
  projects: number;
  sessions: number;
  /** 未完成任务数（`status <> 'done'`）。 */
  openTasks: number;
  toolsReady: number;
}

/** 最近项目：仅数据库列，不含路径存在性等 stat 派生字段。 */
export interface SnapshotProject {
  id: string;
  name: string;
  path: string;
  description: string | null;
  isFavorite: boolean;
  createdAt: string;
  updatedAt: string;
  lastOpenedAt: string | null;
  defaultToolId: string | null;
}

export interface SnapshotLastWorkspace {
  id: string;
  label: string | null;
  projectId: string;
  projectName: string | null;
  projectExists: boolean;
  toolId: string | null;
  toolName: string | null;
  toolAvailable: boolean;
  taskId: string | null;
  taskTitle: string | null;
  restoreLevel: RestoreLevel;
  lastUsedAt: string | null;
  updatedAt: string;
}

export interface SnapshotTaskStats {
  todo: number;
  inProgress: number;
  done: number;
  total: number;
  overdue: number;
}

export interface SnapshotSession {
  id: string;
  projectToolId: string;
  projectId: string;
  toolId: string;
  projectName: string | null;
  toolName: string | null;
  displayName: string;
  nativeSessionId: string | null;
  workingDirectory: string | null;
  status: AiSessionStatus;
  createdAt: string;
  updatedAt: string;
  lastUsedAt: string | null;
}

export interface SnapshotTool {
  toolId: string;
  name: string;
  status: ToolStatus;
}

export interface SnapshotToolSummary {
  total: number;
  ready: number;
  defaultToolId: string | null;
  defaultToolName: string | null;
  lastDetectionAt: string | null;
  tools: SnapshotTool[];
}

export interface WorkspaceSnapshot {
  generatedAt: string;
  counts: SnapshotCounts;
  recentProjects: SnapshotProject[];
  lastWorkspace: SnapshotLastWorkspace | null;
  taskStats: SnapshotTaskStats;
  recentSessions: SnapshotSession[];
  toolSummary: SnapshotToolSummary;
}

/** 读取工作台首屏快照（单次 IPC）。 */
export function getWorkspaceSnapshot(): Promise<WorkspaceSnapshot> {
  return invoke<WorkspaceSnapshot>("get_workspace_snapshot");
}
