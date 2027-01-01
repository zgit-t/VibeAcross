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
import { t } from "../i18n/translate";
import {
  isDesktopRuntime,
  notDesktopMessage,
  toErrorMessage,
} from "../services/backend";
import { runWithConcurrency } from "../services/concurrency";
import * as toolsService from "../services/tools";
import type { ToolConfigInput, ToolEntry, ToolState } from "../types/domain";
import { BUILTIN_TOOL_IDS } from "../config/tools";
import { useRevision } from "./RevisionContext";
import type { DataDomain } from "./RevisionContext";

const EMPTY_STATE: ToolState = { entries: [], lastDetectionAt: null };

/** 全量检测时按工具并发调用的上限（D1.8 / R3）。 */
export const DETECT_CONCURRENCY = 2;

interface ToolsContextValue {
  tools: ToolEntry[];
  lastDetectionAt: string | null;
  loading: boolean;
  /** 是否有检测正在执行。 */
  detecting: boolean;
  error: string | null;
  desktopAvailable: boolean;
  refresh: () => Promise<void>;
  /** 尚未加载时读取一次；已加载或加载中时不重复请求。 */
  ensureLoaded: () => Promise<void>;
  /**
   * 触发检测；不传工具 id 时全量检测（按内置工具并发调用，上限 2），
   * 传工具 id 时只检测该工具。
   */
  detect: (toolId?: string) => Promise<void>;
  /** 仅重新校验一条已保存的配置（路径 / 命令），不触发全量自动检测。 */
  revalidateTool: (id: string) => Promise<void>;
  addTool: (input: ToolConfigInput) => Promise<void>;
  updateTool: (id: string, input: ToolConfigInput) => Promise<void>;
  removeTool: (id: string) => Promise<void>;
  setDefaultTool: (id: string | null) => Promise<void>;
  clearError: () => void;
}

const ToolsContext = createContext<ToolsContextValue | null>(null);

/**
 * 开发工具数据的统一来源。
 *
 * 检测与持久化均由 Rust 后端完成；所有变更命令直接返回最新状态，
 * 因此这里用返回值更新本地状态，无需额外重新拉取。
 */
export function ToolsProvider({ children }: { children: ReactNode }) {
  const desktopAvailable = isDesktopRuntime();
  const { bumpDomain, externalRevisions } = useRevision();
  const [state, setState] = useState<ToolState>(EMPTY_STATE);
  const [loading, setLoading] = useState(desktopAvailable);
  const [detecting, setDetecting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const loadedRef = useRef(false);
  const inflightRef = useRef<Promise<void> | null>(null);

  const load = useCallback(async (): Promise<void> => {
    if (!desktopAvailable) {
      setState(EMPTY_STATE);
      setLoading(false);
      loadedRef.current = true;
      return;
    }
    setLoading(true);
    try {
      const result = await toolsService.listTools();
      setState(result);
      setError(null);
      loadedRef.current = true;
    } catch (cause) {
      setError(toErrorMessage(cause, t("error.readTools")));
    } finally {
      setLoading(false);
    }
  }, [desktopAvailable]);

  const ensureLoaded = useCallback((): Promise<void> => {
    if (loadedRef.current) {
      return Promise.resolve();
    }
    if (inflightRef.current) {
      return inflightRef.current;
    }
    const task = load();
    inflightRef.current = task;
    void task.finally(() => {
      if (inflightRef.current === task) {
        inflightRef.current = null;
      }
    });
    return task;
  }, [load]);

  // 其它窗口 / 后端变更了 tools 域：重取工具状态。
  const externalVersion = externalRevisions.tools;
  const firstExternalRef = useRef(true);
  useEffect(() => {
    if (firstExternalRef.current) {
      firstExternalRef.current = false;
      return;
    }
    if (loadedRef.current) {
      void load();
    }
  }, [externalVersion, load]);

  /** 应用变更命令返回的最新状态，并标记对应域已变更。 */
  const apply = useCallback(
    (next: ToolState, domains: DataDomain[] = ["tools"]) => {
      setState(next);
      setError(null);
      loadedRef.current = true;
      for (const domain of domains) {
        bumpDomain(domain);
      }
    },
    [bumpDomain],
  );

  /** 统一包裹一次「执行命令 → 应用返回状态」的流程；错误保留原始对象向上抛。 */
  const run = useCallback(
    async (
      action: () => Promise<ToolState>,
      domains: DataDomain[] = ["tools"],
    ): Promise<void> => {
      if (!desktopAvailable) {
        throw new Error(notDesktopMessage());
      }
      try {
        const next = await action();
        apply(next, domains);
      } catch (cause) {
        setError(toErrorMessage(cause));
        throw cause;
      }
    },
    [desktopAvailable, apply],
  );

  const detectAll = useCallback(async () => {
    // 按内置工具并发调用（上限 DETECT_CONCURRENCY），不依赖后端单次全量串行。
    const results = await runWithConcurrency(
      BUILTIN_TOOL_IDS,
      DETECT_CONCURRENCY,
      (toolId) => toolsService.detectTools(toolId),
    );
    const rejected = results.filter(
      (result): result is PromiseRejectedResult => result.status === "rejected",
    );
    if (results.length > 0 && rejected.length === results.length) {
      const reason = rejected[0].reason;
      setError(toErrorMessage(reason, t("error.readTools")));
      throw reason;
    }
    // 各次单工具检测的返回是完整状态，但并发完成顺序不定；以最终读取为准。
    let finalState: ToolState;
    try {
      finalState = await toolsService.listTools();
    } catch (cause) {
      setError(toErrorMessage(cause, t("error.readTools")));
      throw cause;
    }
    apply(finalState);
    if (rejected.length > 0) {
      // 部分工具检测失败：保留最终状态，同时如实提示首个失败原因。
      setError(toErrorMessage(rejected[0].reason, t("error.readTools")));
    }
  }, [apply]);

  const detect = useCallback(
    async (toolId?: string) => {
      if (!desktopAvailable) {
        throw new Error(notDesktopMessage());
      }
      setDetecting(true);
      try {
        if (toolId) {
          await run(() => toolsService.detectTools(toolId));
          return;
        }
        await detectAll();
      } finally {
        setDetecting(false);
      }
    },
    [desktopAvailable, run, detectAll],
  );

  const addTool = useCallback(
    (input: ToolConfigInput) => run(() => toolsService.addTool(input)),
    [run],
  );
  const revalidateTool = useCallback(
    (id: string) => run(() => toolsService.revalidateTool(id)),
    [run],
  );
  const updateTool = useCallback(
    (id: string, input: ToolConfigInput) =>
      run(() => toolsService.updateTool(id, input)),
    [run],
  );
  const removeTool = useCallback(
    (id: string) =>
      // 与后端策略表一致：移除工具会影响依赖它的项目默认工具。
      run(() => toolsService.removeTool(id), ["tools", "projects"]),
    [run],
  );
  const setDefaultTool = useCallback(
    (id: string | null) => run(() => toolsService.setDefaultTool(id)),
    [run],
  );

  const value = useMemo<ToolsContextValue>(
    () => ({
      tools: state.entries,
      lastDetectionAt: state.lastDetectionAt,
      loading,
      detecting,
      error,
      desktopAvailable,
      refresh: load,
      ensureLoaded,
      detect,
      revalidateTool,
      addTool,
      updateTool,
      removeTool,
      setDefaultTool,
      clearError: () => setError(null),
    }),
    [
      state,
      loading,
      detecting,
      error,
      desktopAvailable,
      load,
      ensureLoaded,
      detect,
      revalidateTool,
      addTool,
      updateTool,
      removeTool,
      setDefaultTool,
    ],
  );

  return <ToolsContext.Provider value={value}>{children}</ToolsContext.Provider>;
}

export function useTools(): ToolsContextValue {
  const context = useContext(ToolsContext);
  const ensureLoaded = context?.ensureLoaded;
  useEffect(() => {
    if (ensureLoaded) {
      void ensureLoaded();
    }
  }, [ensureLoaded]);
  if (!context) {
    throw new Error("useTools 必须在 ToolsProvider 内部使用。");
  }
  return context;
}
