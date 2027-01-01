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
import { isDesktopRuntime, toErrorMessage } from "../services/backend";
import { getWorkspaceSnapshot } from "../services/snapshot";
import type { WorkspaceSnapshot } from "../services/snapshot";
import { t } from "../i18n/translate";
import { useRevision } from "./RevisionContext";

export interface SnapshotContextValue {
  snapshot: WorkspaceSnapshot | null;
  loading: boolean;
  error: string | null;
  /** 尚未加载时读取一次；已有快照或正在加载时复用，不重复请求。 */
  ensureLoaded: () => Promise<void>;
  /** 强制重新读取（覆盖旧结果）。 */
  refresh: () => Promise<void>;
}

const SnapshotContext = createContext<SnapshotContextValue | null>(null);

/**
 * 首屏快照（N1 `get_workspace_snapshot`）数据源。
 *
 * 不在 Provider 挂载时自动请求：由消费方通过 `useWorkspaceSnapshot()` 触发，
 * 没有消费者的视图不会产生这次 IPC。任一业务域版本变化后，消费方会刷新快照；
 * 并发请求合并为一次，带请求令牌丢弃过期响应。
 */
export function SnapshotProvider({ children }: { children: ReactNode }) {
  const desktopAvailable = isDesktopRuntime();
  const [snapshot, setSnapshot] = useState<WorkspaceSnapshot | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const loadedRef = useRef(false);
  const inflightRef = useRef<Promise<void> | null>(null);
  const requestRef = useRef(0);

  const load = useCallback(
    async (force: boolean): Promise<void> => {
      if (!desktopAvailable) {
        setLoading(false);
        return;
      }
      if (!force && loadedRef.current) {
        return;
      }
      if (inflightRef.current) {
        return inflightRef.current;
      }
      const token = requestRef.current + 1;
      requestRef.current = token;
      setLoading(true);
      const task = (async () => {
        try {
          const next = await getWorkspaceSnapshot();
          if (requestRef.current !== token) {
            return;
          }
          loadedRef.current = true;
          setSnapshot(next);
          setError(null);
        } catch (cause) {
          if (requestRef.current !== token) {
            return;
          }
          setError(toErrorMessage(cause, t("error.readSnapshot")));
        } finally {
          if (requestRef.current === token) {
            setLoading(false);
            inflightRef.current = null;
          }
        }
      })();
      inflightRef.current = task;
      return task;
    },
    [desktopAvailable],
  );

  const ensureLoaded = useCallback(() => load(false), [load]);
  const refresh = useCallback(() => load(true), [load]);

  const value = useMemo<SnapshotContextValue>(
    () => ({ snapshot, loading, error, ensureLoaded, refresh }),
    [snapshot, loading, error, ensureLoaded, refresh],
  );

  return (
    <SnapshotContext.Provider value={value}>{children}</SnapshotContext.Provider>
  );
}

/**
 * 消费首屏快照：首次挂载读取一次；任一业务域版本变化后刷新。
 * 只有调用该 Hook 的组件挂载期间才会产生快照 IPC。
 */
export function useWorkspaceSnapshot(): SnapshotContextValue {
  const context = useContext(SnapshotContext);
  if (!context) {
    throw new Error("useWorkspaceSnapshot 必须在 SnapshotProvider 内部使用。");
  }
  const { revisions } = useRevision();
  const key = `${revisions.projects}:${revisions.sessions}:${revisions.tasks}:${revisions.tools}:${revisions.workspace}`;
  const firstRef = useRef(true);

  useEffect(() => {
    if (firstRef.current) {
      firstRef.current = false;
      void context.ensureLoaded();
      return;
    }
    void context.refresh();
  }, [key, context.ensureLoaded, context.refresh]);

  return context;
}
