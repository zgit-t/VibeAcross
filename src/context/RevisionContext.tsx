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
import { listen } from "@tauri-apps/api/event";
import { isDesktopRuntime } from "../services/backend";
import { currentWindowLabel } from "./windowLabel";

/** 数据域，与后端 `DataDomain` 序列化值一致。 */
export type DataDomain =
  | "projects"
  | "sessions"
  | "tasks"
  | "tools"
  | "workspace"
  | "settings";

export const DATA_DOMAINS: readonly DataDomain[] = [
  "projects",
  "sessions",
  "tasks",
  "tools",
  "workspace",
  "settings",
];

/** 后端数据变更失效事件（契约：`{ domain, source }`，无业务数据）。 */
export const DATA_CHANGED_EVENT = "vibeacross://data-changed";

export function isDataDomain(value: unknown): value is DataDomain {
  return (
    typeof value === "string" &&
    (DATA_DOMAINS as readonly string[]).includes(value)
  );
}

type DomainRevisions = Record<DataDomain, number>;

export interface DataChangedNotification {
  domain: DataDomain;
  source: string;
}

/**
 * 解析 `data-changed` 载荷。
 *
 * 只接受 `{ domain, source }` 且 `source` 非空的载荷；`source` 等于自身窗口
 * label 时视为自身回声，忽略。非法载荷也忽略。
 */
export function parseDataChanged(
  raw: unknown,
  selfLabel: string,
): DataChangedNotification | null {
  if (typeof raw !== "object" || raw === null) {
    return null;
  }
  const record = raw as Record<string, unknown>;
  if (!isDataDomain(record.domain)) {
    return null;
  }
  if (typeof record.source !== "string" || record.source.length === 0) {
    return null;
  }
  if (record.source === selfLabel) {
    return null;
  }
  return { domain: record.domain, source: record.source };
}

function emptyRevisions(): DomainRevisions {
  return {
    projects: 0,
    sessions: 0,
    tasks: 0,
    tools: 0,
    workspace: 0,
    settings: 0,
  };
}

function documentVisible(): boolean {
  return typeof document === "undefined" || document.visibilityState === "visible";
}

/**
 * 域级数据版本号。
 *
 * - `revisions[domain]`：本地写操作成功与其它窗口 / 后端变更都会递增，驱动
 *   对应域的列表 / 派生数据重新读取（快照、任务统计等）。
 * - `externalRevisions[domain]`：仅由 `vibeacross://data-changed`（非自身来源）
 *   递增；持有该域本地状态的数据源（projects / tools / workspace）据此重取，
 *   避免把自己的写操作（已做局部更新）再触发一次整表重取。
 * - `revision`：所有域版本之和，保留给仍需「任何数据变化即刷新」的旧调用方。
 *
 * `data-changed` 规则（D1.6 §7）：忽略 `source == 自身 label`；否则标脏，
 * 文档可见时立即递增，不可见时等到再次可见 / 失焦恢复时统一提交。
 */
interface RevisionContextValue {
  /** 所有域版本之和（兼容旧调用方）。 */
  revision: number;
  revisions: DomainRevisions;
  externalRevisions: DomainRevisions;
  /** 使全部域失效（兼容旧调用方；新代码优先使用 `bumpDomain`）。 */
  bumpRevision: () => void;
  /** 标记单个域已变更（本地写操作成功后调用）。 */
  bumpDomain: (domain: DataDomain) => void;
  desktopAvailable: boolean;
}

const RevisionContext = createContext<RevisionContextValue | null>(null);

export function RevisionProvider({ children }: { children: ReactNode }) {
  const desktopAvailable = isDesktopRuntime();
  const [revisions, setRevisions] = useState<DomainRevisions>(emptyRevisions);
  const [externalRevisions, setExternalRevisions] =
    useState<DomainRevisions>(emptyRevisions);
  const dirtyRef = useRef<Set<DataDomain>>(new Set());

  const bumpDomains = useCallback(
    (domains: readonly DataDomain[], external: boolean) => {
      if (domains.length === 0) {
        return;
      }
      setRevisions((prev) => {
        const next = { ...prev };
        for (const domain of domains) {
          next[domain] = prev[domain] + 1;
        }
        return next;
      });
      if (external) {
        setExternalRevisions((prev) => {
          const next = { ...prev };
          for (const domain of domains) {
            next[domain] = prev[domain] + 1;
          }
          return next;
        });
      }
    },
    [],
  );

  const bumpDomain = useCallback(
    (domain: DataDomain) => bumpDomains([domain], false),
    [bumpDomains],
  );

  const bumpRevision = useCallback(
    () => bumpDomains(DATA_DOMAINS, false),
    [bumpDomains],
  );

  const flushDirty = useCallback(() => {
    if (dirtyRef.current.size === 0) {
      return;
    }
    const domains = Array.from(dirtyRef.current);
    dirtyRef.current.clear();
    bumpDomains(domains, true);
  }, [bumpDomains]);

  // 监听跨窗口 / 后端数据变更失效通知。
  useEffect(() => {
    if (!desktopAvailable || typeof window === "undefined") {
      return;
    }
    let cancelled = false;
    let unlisten: (() => void) | undefined;

    const handleEvent = (payload: unknown) => {
      if (cancelled) {
        return;
      }
      const notification = parseDataChanged(payload, currentWindowLabel());
      if (!notification) {
        return;
      }
      dirtyRef.current.add(notification.domain);
      if (documentVisible()) {
        flushDirty();
      }
    };

    try {
      const subscribing = listen<unknown>(DATA_CHANGED_EVENT, (event) => {
        handleEvent(event.payload);
      });
      Promise.resolve(subscribing)
        .then((fn) => {
          if (cancelled) {
            fn();
          } else {
            unlisten = fn;
          }
        })
        .catch(() => undefined);
    } catch {
      // 非 Tauri 宿主（或测试桩缺少 listen）时没有跨窗口事件，不影响本地版本号。
    }

    const handleVisible = () => {
      if (documentVisible()) {
        flushDirty();
      }
    };
    document.addEventListener("visibilitychange", handleVisible);
    window.addEventListener("focus", handleVisible);

    return () => {
      cancelled = true;
      document.removeEventListener("visibilitychange", handleVisible);
      window.removeEventListener("focus", handleVisible);
      if (unlisten) {
        unlisten();
      }
    };
  }, [desktopAvailable, flushDirty]);

  const revision = useMemo(
    () => DATA_DOMAINS.reduce((sum, domain) => sum + revisions[domain], 0),
    [revisions],
  );

  const value = useMemo<RevisionContextValue>(
    () => ({
      revision,
      revisions,
      externalRevisions,
      bumpRevision,
      bumpDomain,
      desktopAvailable,
    }),
    [
      revision,
      revisions,
      externalRevisions,
      bumpRevision,
      bumpDomain,
      desktopAvailable,
    ],
  );

  return (
    <RevisionContext.Provider value={value}>{children}</RevisionContext.Provider>
  );
}

export function useRevision(): RevisionContextValue {
  const context = useContext(RevisionContext);
  if (!context) {
    throw new Error("useRevision 必须在 RevisionProvider 内部使用。");
  }
  return context;
}

/** 订阅单个域的版本号（本地与外部变更都会变化）。 */
export function useDomainRevision(domain: DataDomain): number {
  return useRevision().revisions[domain];
}

/** 订阅单个域的外部（其它窗口 / 后端）变更版本号。 */
export function useExternalDomainRevision(domain: DataDomain): number {
  return useRevision().externalRevisions[domain];
}
