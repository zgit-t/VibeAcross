import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { ReactNode } from "react";
import type {
  LaunchResult,
  WorkspaceSession,
  WorkspaceSessionInput,
} from "../types/domain";
import { t } from "../i18n/translate";
import {
  isDesktopRuntime,
  notDesktopMessage,
  toErrorMessage,
} from "../services/backend";
import * as workspaceService from "../services/workspace";
import { useRevision } from "./RevisionContext";
import type { DataDomain } from "./RevisionContext";
import { useApp } from "./AppContext";

type AutoRestoreState = "idle" | "running" | "success" | "failed";

export interface AutoRestoreStatus {
  state: AutoRestoreState;
  /** 面向用户的简短结果说明；idle/running 时为 null。 */
  message: string | null;
}

interface WorkspaceContextValue {
  sessions: WorkspaceSession[];
  /** 最近一次使用的工作上下文（列表首项）；没有记录时为 null。 */
  lastSession: WorkspaceSession | null;
  loading: boolean;
  error: string | null;
  desktopAvailable: boolean;
  refresh: () => Promise<void>;
  /** 尚未加载时读取一次；已加载或加载中时不重复请求。 */
  ensureLoaded: () => Promise<void>;
  clearError: () => void;
  createSession: (input: WorkspaceSessionInput) => Promise<WorkspaceSession>;
  updateSession: (
    id: string,
    input: WorkspaceSessionInput,
  ) => Promise<WorkspaceSession>;
  deleteSession: (id: string) => Promise<void>;
  /** 恢复工作上下文；`toolId` 为 null 时使用记录中保存的工具。 */
  restoreSession: (id: string, toolId?: string | null) => Promise<LaunchResult>;
  /** 启动时自动恢复的结果状态（供界面展示，默认不会自动启动外部程序）。 */
  autoRestore: AutoRestoreStatus;
  dismissAutoRestore: () => void;
}

const WorkspaceContext = createContext<WorkspaceContextValue | null>(null);

/** 与后端 `list_workspace_sessions` 的 ORDER BY 对齐的本地排序。 */
export function compareWorkspaceSessions(
  a: WorkspaceSession,
  b: WorkspaceSession,
): number {
  const aMissing = !a.lastUsedAt;
  const bMissing = !b.lastUsedAt;
  if (aMissing !== bMissing) {
    return aMissing ? 1 : -1;
  }
  if (!aMissing && !bMissing && a.lastUsedAt !== b.lastUsedAt) {
    return b.lastUsedAt!.localeCompare(a.lastUsedAt!);
  }
  if (a.updatedAt !== b.updatedAt) {
    return b.updatedAt.localeCompare(a.updatedAt);
  }
  return a.id.localeCompare(b.id);
}

/**
 * 工作上下文数据的统一来源（Phase 7）。
 *
 * 所有读写均通过 Rust 后端命令完成；增删改用返回记录局部更新，恢复操作由
 * 后端写入最近使用时间与恢复结果，成功后重新读取列表以对齐真实状态。
 * 启动自动恢复默认关闭，仅在用户于设置中明确开启、且已完成设置与列表加载后
 * 执行一次——因此仅在开启自动恢复或页面消费数据时才在启动阶段读取列表。
 */
export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const desktopAvailable = isDesktopRuntime();
  const { bumpDomain, externalRevisions } = useRevision();
  const { settingsLoaded, autoRestoreLastContext } = useApp();

  const [sessions, setSessions] = useState<WorkspaceSession[]>([]);
  const [loading, setLoading] = useState(desktopAvailable);
  const [error, setError] = useState<string | null>(null);
  const [autoRestore, setAutoRestore] = useState<AutoRestoreStatus>({
    state: "idle",
    message: null,
  });
  const requestRef = useRef(0);
  const loadedRef = useRef(false);
  const inflightRef = useRef<Promise<void> | null>(null);

  const requestLoad = useCallback(async (): Promise<void> => {
    if (!desktopAvailable) {
      setSessions([]);
      setLoading(false);
      loadedRef.current = true;
      return;
    }
    const token = requestRef.current + 1;
    requestRef.current = token;
    setLoading(true);
    try {
      const result = await workspaceService.listWorkspaceSessions();
      if (requestRef.current !== token) {
        return;
      }
      setSessions(result);
      setError(null);
      loadedRef.current = true;
    } catch (cause) {
      if (requestRef.current !== token) {
        return;
      }
      setError(toErrorMessage(cause, t("error.readWorkspace")));
    } finally {
      if (requestRef.current === token) {
        setLoading(false);
      }
    }
  }, [desktopAvailable]);

  const ensureLoaded = useCallback((): Promise<void> => {
    if (loadedRef.current) {
      return Promise.resolve();
    }
    if (inflightRef.current) {
      return inflightRef.current;
    }
    const task = requestLoad();
    inflightRef.current = task;
    void task.finally(() => {
      if (inflightRef.current === task) {
        inflightRef.current = null;
      }
    });
    return task;
  }, [requestLoad]);

  const refresh = useCallback(() => requestLoad(), [requestLoad]);

  // 开启「启动时自动恢复」时，即使当前视图不消费工作上下文数据也需提前读取列表。
  useEffect(() => {
    if (!desktopAvailable) {
      return;
    }
    if (settingsLoaded && autoRestoreLastContext) {
      void ensureLoaded();
    }
  }, [desktopAvailable, settingsLoaded, autoRestoreLastContext, ensureLoaded]);

  // 其它窗口 / 后端变更了 workspace 域：重取整表。
  const externalVersion = externalRevisions.workspace;
  const firstExternalRef = useRef(true);
  useEffect(() => {
    if (firstExternalRef.current) {
      firstExternalRef.current = false;
      return;
    }
    if (loadedRef.current) {
      void requestLoad();
    }
  }, [externalVersion, requestLoad]);

  const lastSession = sessions.length > 0 ? sessions[0] : null;

  const applySession = useCallback(
    (updated: WorkspaceSession) => {
      // 极端情况（返回值缺失）：退回读取整表，避免用无效记录污染列表。
      if (!updated || typeof updated.id !== "string") {
        void requestLoad();
        return;
      }
      setSessions((prev) => {
        const exists = prev.some((session) => session.id === updated.id);
        const merged = exists
          ? prev.map((session) =>
              session.id === updated.id ? updated : session,
            )
          : [...prev, updated];
        return merged.sort(compareWorkspaceSessions);
      });
    },
    [requestLoad],
  );

  /**
   * 增删改写操作统一流程：成功后用返回记录局部更新，并标记 workspace 域；
   * 失败时保留后端返回的原始错误对象向上抛。
   */
  const mutate = useCallback(
    async <T,>(
      action: () => Promise<T>,
      apply: (result: T) => void,
      domains: DataDomain[] = ["workspace"],
    ): Promise<T> => {
      if (!desktopAvailable) {
        throw new Error(notDesktopMessage());
      }
      const result = await action();
      setError(null);
      apply(result);
      loadedRef.current = true;
      for (const domain of domains) {
        bumpDomain(domain);
      }
      return result;
    },
    [desktopAvailable, bumpDomain],
  );

  const restoreSession = useCallback(
    async (id: string, toolId: string | null = null): Promise<LaunchResult> => {
      if (!desktopAvailable) {
        throw new Error(notDesktopMessage());
      }
      const result = await workspaceService.restoreWorkspaceSession(id, toolId);
      setError(null);
      // 恢复结果（最近使用时间、恢复状态）由后端写入；列表重新读取以对齐真实值。
      await requestLoad();
      // 与后端策略表一致：恢复工作上下文同时影响 workspace 与 projects 域。
      bumpDomain("workspace");
      bumpDomain("projects");
      return result;
    },
    [desktopAvailable, requestLoad, bumpDomain],
  );

  // 启动时自动恢复：仅在用户显式开启、且设置与列表均就绪后尝试一次。
  const attemptedRef = useRef(false);
  useEffect(() => {
    if (attemptedRef.current || !desktopAvailable || !settingsLoaded || loading) {
      return;
    }
    attemptedRef.current = true;
    if (!autoRestoreLastContext || !lastSession) {
      return;
    }
    const target = lastSession;
    const name =
      target.label ?? target.projectName ?? t("workspace.autoRestore.fallbackName");
    setAutoRestore({ state: "running", message: null });
    void (async () => {
      try {
        await restoreSession(target.id);
        setAutoRestore({
          state: "success",
          message: t("workspace.autoRestore.success", { name }),
        });
      } catch (cause) {
        // 自动恢复失败时退回正常界面，不影响应用使用。
        setAutoRestore({
          state: "failed",
          message: toErrorMessage(
            cause,
            t("workspace.autoRestore.failed", { name }),
          ),
        });
      }
    })();
  }, [desktopAvailable, settingsLoaded, loading, autoRestoreLastContext, lastSession, restoreSession]);

  const value = useMemo<WorkspaceContextValue>(
    () => ({
      sessions,
      lastSession,
      loading,
      error,
      desktopAvailable,
      refresh,
      ensureLoaded,
      clearError: () => setError(null),
      createSession: (input) =>
        mutate(() => workspaceService.createWorkspaceSession(input), applySession),
      updateSession: (id, input) =>
        mutate(
          () => workspaceService.updateWorkspaceSession(id, input),
          applySession,
        ),
      deleteSession: (id) =>
        mutate(
          () => workspaceService.deleteWorkspaceSession(id),
          () => {
            setSessions((prev) => prev.filter((session) => session.id !== id));
          },
        ).then(() => undefined),
      restoreSession,
      autoRestore,
      dismissAutoRestore: () => setAutoRestore({ state: "idle", message: null }),
    }),
    [
      sessions,
      lastSession,
      loading,
      error,
      desktopAvailable,
      refresh,
      ensureLoaded,
      mutate,
      applySession,
      restoreSession,
      autoRestore,
    ],
  );

  return (
    <WorkspaceContext.Provider value={value}>
      {children}
    </WorkspaceContext.Provider>
  );
}

export function useWorkspace(): WorkspaceContextValue {
  const context = useContext(WorkspaceContext);
  const ensureLoaded = context?.ensureLoaded;
  useEffect(() => {
    if (ensureLoaded) {
      void ensureLoaded();
    }
  }, [ensureLoaded]);
  if (!context) {
    throw new Error("useWorkspace 必须在 WorkspaceProvider 内部使用。");
  }
  return context;
}
