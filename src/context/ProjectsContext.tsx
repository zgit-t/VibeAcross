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
  Project,
  ProjectHealth,
  ProjectSort,
} from "../types/domain";
import { t } from "../i18n/translate";
import {
  isDesktopRuntime,
  notDesktopMessage,
  toErrorMessage,
} from "../services/backend";
import * as projectsService from "../services/projects";
import type {
  CreateProjectInput,
  ImportProjectInput,
} from "../services/projects";
import { useRevision } from "./RevisionContext";
import type { DataDomain } from "./RevisionContext";

interface ProjectsContextValue {
  projects: Project[];
  loading: boolean;
  error: string | null;
  /** 数据后端（Tauri 桌面运行时）是否可用。 */
  desktopAvailable: boolean;
  sort: ProjectSort;
  setSort: (sort: ProjectSort) => void;
  refresh: () => Promise<void>;
  /** 尚未加载时读取一次；已加载或加载中时不重复请求。 */
  ensureLoaded: () => Promise<void>;
  clearError: () => void;
  createProject: (input: CreateProjectInput) => Promise<Project>;
  importProject: (input: ImportProjectInput) => Promise<Project>;
  renameProject: (id: string, name: string) => Promise<void>;
  updateDescription: (id: string, description: string | null) => Promise<void>;
  setFavorite: (id: string, value: boolean) => Promise<void>;
  relocate: (id: string, path: string) => Promise<void>;
  remove: (id: string, deleteFolder?: boolean) => Promise<void>;
  touchOpened: (id: string) => Promise<void>;
  /** 设置或清除项目的默认开发工具。 */
  setProjectTool: (id: string, toolId: string | null) => Promise<void>;
  /** 在项目目录中启动工具；`toolId` 为 null 时使用默认工具。 */
  launchProject: (id: string, toolId: string | null) => Promise<LaunchResult>;
  /** 在系统文件管理器中打开项目目录。 */
  openDirectory: (id: string) => Promise<void>;
  /** 按需检查项目健康状态；`revalidate` 时先重新校验默认工具路径。 */
  checkHealth: (id: string, revalidate?: boolean) => Promise<ProjectHealth>;
}

const ProjectsContext = createContext<ProjectsContextValue | null>(null);

/** 与后端 `list_projects` 的 ORDER BY 对齐的本地排序（写操作局部更新后保持顺序）。 */
function compareProjects(a: Project, b: Project, sort: ProjectSort): number {
  if (sort === "name") {
    const left = a.name.toLowerCase();
    const right = b.name.toLowerCase();
    if (left !== right) {
      return left < right ? -1 : 1;
    }
    return a.id.localeCompare(b.id);
  }
  if (sort === "created") {
    if (a.createdAt !== b.createdAt) {
      return b.createdAt.localeCompare(a.createdAt);
    }
    return a.id.localeCompare(b.id);
  }
  // recent：从未访问的排最后，其余按最近访问倒序，其次创建时间倒序。
  if (!a.lastOpenedAt && !b.lastOpenedAt) {
    return b.createdAt.localeCompare(a.createdAt);
  }
  if (!a.lastOpenedAt) {
    return 1;
  }
  if (!b.lastOpenedAt) {
    return -1;
  }
  if (a.lastOpenedAt !== b.lastOpenedAt) {
    return b.lastOpenedAt.localeCompare(a.lastOpenedAt);
  }
  return b.createdAt.localeCompare(a.createdAt);
}

/** 供测试使用的项目列表本地排序。 */
export function sortProjects(list: Project[], sort: ProjectSort): Project[] {
  return [...list].sort((a, b) => compareProjects(a, b, sort));
}

/**
 * 项目数据的统一来源。
 *
 * 所有读写都通过 Rust 后端命令完成，前端只做展示与本地搜索/筛选。
 * 写操作成功后用后端返回值局部更新列表（不整表重取）；其它窗口的
 * `data-changed`（projects 域）或排序变化时才重新读取。
 */
export function ProjectsProvider({ children }: { children: ReactNode }) {
  const desktopAvailable = isDesktopRuntime();
  const { bumpDomain, externalRevisions } = useRevision();
  const [projects, setProjects] = useState<Project[]>([]);
  const [loading, setLoading] = useState(desktopAvailable);
  const [error, setError] = useState<string | null>(null);
  const [sort, setSort] = useState<ProjectSort>("recent");
  const loadRef = useRef(0);
  const loadedRef = useRef(false);
  const inflightRef = useRef<Promise<void> | null>(null);
  const sortRef = useRef<ProjectSort>(sort);
  sortRef.current = sort;

  const requestLoad = useCallback(
    async (nextSort: ProjectSort): Promise<void> => {
      if (!desktopAvailable) {
        setProjects([]);
        setLoading(false);
        loadedRef.current = true;
        return;
      }
      // 带请求令牌，丢弃过期响应，避免快速切换 / 连续变更时旧结果覆盖新状态。
      const token = loadRef.current + 1;
      loadRef.current = token;
      setLoading(true);
      try {
        const result = await projectsService.listProjects(nextSort);
        if (loadRef.current !== token) {
          return;
        }
        setProjects(result);
        setError(null);
        loadedRef.current = true;
      } catch (cause) {
        if (loadRef.current !== token) {
          return;
        }
        setError(toErrorMessage(cause, t("error.readProjects")));
      } finally {
        if (loadRef.current === token) {
          setLoading(false);
        }
      }
    },
    [desktopAvailable],
  );

  const ensureLoaded = useCallback((): Promise<void> => {
    if (loadedRef.current) {
      return Promise.resolve();
    }
    if (inflightRef.current) {
      return inflightRef.current;
    }
    const task = requestLoad(sortRef.current);
    inflightRef.current = task;
    void task.finally(() => {
      if (inflightRef.current === task) {
        inflightRef.current = null;
      }
    });
    return task;
  }, [requestLoad]);

  const refresh = useCallback(() => requestLoad(sortRef.current), [requestLoad]);

  // 排序变化时（已加载的前提下）重新读取，保证与后端排序一致。
  useEffect(() => {
    if (loadedRef.current) {
      void requestLoad(sort);
    }
  }, [sort, requestLoad]);

  // 其它窗口 / 后端变更了 projects 域：重取整表。
  const externalVersion = externalRevisions.projects;
  const firstExternalRef = useRef(true);
  useEffect(() => {
    if (firstExternalRef.current) {
      firstExternalRef.current = false;
      return;
    }
    if (loadedRef.current) {
      void requestLoad(sortRef.current);
    }
  }, [externalVersion, requestLoad]);

  /** 用单条最新记录更新（或插入）列表，并按当前排序重排。 */
  const applyProject = useCallback(
    (updated: Project) => {
      // 极端情况（返回值缺失）：退回读取整表，避免用无效记录污染列表。
      if (!updated || typeof updated.id !== "string") {
        void requestLoad(sortRef.current);
        return;
      }
      setProjects((prev) => {
        const exists = prev.some((project) => project.id === updated.id);
        const merged = exists
          ? prev.map((project) =>
              project.id === updated.id ? updated : project,
            )
          : [...prev, updated];
        return sortProjects(merged, sortRef.current);
      });
    },
    [requestLoad],
  );

  /**
   * 写操作统一流程：成功后用返回记录局部更新，并标记对应域已变更；
   * 失败时保留后端返回的原始错误对象（BackendError）向上抛。
   */
  const mutate = useCallback(
    async <T,>(
      action: () => Promise<T>,
      apply: (result: T) => void,
      domains: DataDomain[],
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

  const value = useMemo<ProjectsContextValue>(
    () => ({
      projects,
      loading,
      error,
      desktopAvailable,
      sort,
      setSort,
      refresh,
      ensureLoaded,
      clearError: () => setError(null),
      createProject: (input) =>
        mutate(
          () => projectsService.createProject(input),
          applyProject,
          ["projects"],
        ),
      importProject: (input) =>
        mutate(
          () => projectsService.importProject(input),
          applyProject,
          ["projects"],
        ),
      renameProject: (id, name) =>
        mutate(
          () => projectsService.renameProject(id, name),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      updateDescription: (id, description) =>
        mutate(
          () => projectsService.updateProjectDescription(id, description),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      setFavorite: (id, value) =>
        mutate(
          () => projectsService.setProjectFavorite(id, value),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      relocate: (id, path) =>
        mutate(
          () => projectsService.relocateProject(id, path),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      remove: (id, deleteFolder = false) =>
        mutate(
          () => projectsService.removeProject(id, deleteFolder),
          () => {
            setProjects((prev) => prev.filter((project) => project.id !== id));
          },
          // 与后端策略表一致：移除项目同时影响其会话与任务。
          ["projects", "sessions", "tasks"],
        ).then(() => undefined),
      touchOpened: (id) =>
        mutate(
          () => projectsService.touchProjectOpened(id),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      setProjectTool: (id, toolId) =>
        mutate(
          () => projectsService.setProjectTool(id, toolId),
          applyProject,
          ["projects"],
        ).then(() => undefined),
      launchProject: async (id, toolId) => {
        if (!desktopAvailable) {
          throw new Error(notDesktopMessage());
        }
        const result = await projectsService.launchProject(id, toolId);
        // 显式指定工具时后端可能写入默认关联（取决于基线是否过期）；
        // 读取单条最新记录同步，避免整表重取。
        if (toolId) {
          try {
            const fresh = await projectsService.getProject(id);
            applyProject(fresh);
          } catch {
            // 项目可能刚刚被移除；忽略即可，下次刷新会对齐。
          }
        }
        bumpDomain("projects");
        return result;
      },
      openDirectory: async (id) => {
        if (!desktopAvailable) {
          throw new Error(notDesktopMessage());
        }
        await projectsService.openProjectDir(id);
      },
      checkHealth: async (id, revalidate = false) => {
        if (!desktopAvailable) {
          throw new Error(notDesktopMessage());
        }
        return projectsService.checkProjectHealth(id, revalidate);
      },
    }),
    [
      projects,
      loading,
      error,
      desktopAvailable,
      sort,
      refresh,
      ensureLoaded,
      mutate,
      applyProject,
      bumpDomain,
    ],
  );

  return (
    <ProjectsContext.Provider value={value}>{children}</ProjectsContext.Provider>
  );
}

export function useProjects(): ProjectsContextValue {
  const context = useContext(ProjectsContext);
  const ensureLoaded = context?.ensureLoaded;
  useEffect(() => {
    if (ensureLoaded) {
      void ensureLoaded();
    }
  }, [ensureLoaded]);
  if (!context) {
    throw new Error("useProjects 必须在 ProjectsProvider 内部使用。");
  }
  return context;
}
