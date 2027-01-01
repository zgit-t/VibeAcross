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
import { updateSettings } from "../services/settings";
import { loadBootstrapSettings } from "./settingsBootstrap";
import { readPreference, writePreference } from "../services/preferences";
import { normalizeLocale, setLocale as setActiveLocale } from "../i18n/locale";
import type { Locale } from "../i18n/locale";
import { t } from "../i18n/translate";
import {
  AUTO_CHECK_INTERVAL,
  AUTO_CHECK_START_DELAY_MS,
  checkForUpdates,
  getUpdateState,
  isAutoCheckSnoozed,
} from "../services/updater";
import type { AppSettings } from "../types/domain";
import type { RouteParams, ViewId } from "../types/navigation";
import { getTutorial } from "../features/tutorials/tutorials";
import { clearRouteParams, navigateTo, useRoute } from "./navigation";

const EMPTY_SETTINGS: AppSettings = {
  defaultProjectFolder: null,
  theme: null,
  showLastContextOnStartup: true,
  autoRestoreLastContext: false,
  language: null,
  autoUpdate: false,
};

/** 界面语言的本地偏好键（SQLite 为主，localStorage 用于快速启动）。 */
const LANGUAGE_STORAGE_KEY = "vibeacross.language";
/** 左轨折叠偏好的本地键（D1.5：≥1280 默认展开，<1280 默认折叠）。 */
const SIDEBAR_STORAGE_KEY = "vibeacross.sidebarCollapsed";

function readStoredLanguage(): Locale {
  return normalizeLocale(readPreference(LANGUAGE_STORAGE_KEY));
}

function persistLanguage(locale: Locale): void {
  writePreference(LANGUAGE_STORAGE_KEY, locale);
}

function readSidebarCollapsed(): boolean {
  const stored = readPreference(SIDEBAR_STORAGE_KEY);
  if (stored === "1") {
    return true;
  }
  if (stored === "0") {
    return false;
  }
  return typeof window !== "undefined" ? window.innerWidth < 1280 : false;
}

// 首帧前同步模块级语言，避免格式化工具与粗粒度组件使用过期语言。
setActiveLocale(readStoredLanguage());

interface AppContextValue {
  activeView: ViewId;
  navigate: (view: ViewId, params?: RouteParams) => void;
  /** 打开 Projects 页面并定位到指定项目的详情弹窗（深链）。 */
  openProject: (projectId: string) => void;
  /** 待处理的项目深链 id；由 Projects 页面消费后清除。 */
  pendingProjectId: string | null;
  clearPendingProject: () => void;
  /** 打开 Tasks 页面并定位到指定任务（深链）。 */
  openTask: (taskId: string) => void;
  /** 待处理的任务深链 id；由 Tasks 页面消费后清除。 */
  pendingTaskId: string | null;
  clearPendingTask: () => void;
  /** 打开 Sessions 页面并定位到指定工作上下文（深链）。 */
  openSession: (sessionId: string) => void;
  /** 待处理的工作上下文深链 id；由 Sessions 页面消费后清除。 */
  pendingSessionId: string | null;
  clearPendingSession: () => void;

  /** 打开教程中心并定位到指定工具的教程；`anchor` 可定位到具体章节。 */
  openTutorial: (toolId: string, name: string, anchor?: string | null) => void;
  /** 待处理的教程深链；由教程中心消费后清除。 */
  pendingTutorial: {
    toolId: string;
    name: string;
    anchor: string | null;
  } | null;
  clearPendingTutorial: () => void;

  sidebarCollapsed: boolean;
  toggleSidebar: () => void;

  /** 从 SQLite 载入的应用设置。 */
  settings: AppSettings;
  /** 设置是否已从 SQLite 载入完成（浏览器模式下立即为 true）。 */
  settingsLoaded: boolean;
  defaultProjectFolder: string | null;
  setDefaultProjectFolder: (folder: string | null) => void;
  /** 启动时显示最近的工作上下文（Level 1）。 */
  showLastContextOnStartup: boolean;
  setShowLastContextOnStartup: (value: boolean) => void;
  /** 启动时自动恢复最近的工作上下文（默认关闭）。 */
  autoRestoreLastContext: boolean;
  setAutoRestoreLastContext: (value: boolean) => void;
  /** 自动检查应用更新（默认关闭）。 */
  autoUpdate: boolean;
  setAutoUpdate: (value: boolean) => void;
  /** 当前界面语言。 */
  language: Locale;
  setLanguage: (locale: Locale) => void;
  /** 设置持久化失败时的提示信息。 */
  settingsError: string | null;
  clearSettingsError: () => void;

  aboutOpen: boolean;
  openAbout: () => void;
  closeAbout: () => void;
}

const AppContext = createContext<AppContextValue | null>(null);

export function AppProvider({ children }: { children: ReactNode }) {
  const route = useRoute();
  const activeView = route.view;
  const tutorialNamesRef = useRef(new Map<string, string>());
  const [sidebarCollapsed, setSidebarCollapsed] = useState(readSidebarCollapsed);
  const [aboutOpen, setAboutOpen] = useState(false);

  const [settings, setSettings] = useState<AppSettings>(EMPTY_SETTINGS);
  const [language, setLanguageState] = useState<Locale>(readStoredLanguage);
  const [settingsLoaded, setSettingsLoaded] = useState(!isDesktopRuntime());
  const [settingsError, setSettingsError] = useState<string | null>(null);
  const settingsRef = useRef(settings);
  settingsRef.current = settings;

  // 首帧后从 SQLite 读取真实设置（主题、默认项目文件夹、恢复选项）。
  useEffect(() => {
    if (!isDesktopRuntime()) {
      setSettingsLoaded(true);
      return;
    }
    let cancelled = false;
    (async () => {
      try {
        const loaded = await loadBootstrapSettings();
        if (cancelled) {
          return;
        }
        setSettings(loaded);
        if (loaded.language) {
          const stored = normalizeLocale(loaded.language);
          setLanguageState(stored);
          setActiveLocale(stored);
          persistLanguage(stored);
        }
      } catch {
        // 读取失败时保留 localStorage 中的主题作为回退，不影响应用启动。
      } finally {
        if (!cancelled) {
          setSettingsLoaded(true);
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  // 自动检查更新：仅在用户开启且已载入设置后启动；启动延迟 + 固定间隔。
  useEffect(() => {
    if (!settingsLoaded || !settings.autoUpdate || !isDesktopRuntime()) {
      return;
    }
    let cancelled = false;
    const runIfIdle = () => {
      if (cancelled || isAutoCheckSnoozed()) {
        return;
      }
      const { phase } = getUpdateState();
      if (phase === "checking" || phase === "downloading" || phase === "installing") {
        return;
      }
      void checkForUpdates();
    };
    const startTimer = window.setTimeout(runIfIdle, AUTO_CHECK_START_DELAY_MS);
    const interval = window.setInterval(runIfIdle, AUTO_CHECK_INTERVAL);
    return () => {
      cancelled = true;
      window.clearTimeout(startTimer);
      window.clearInterval(interval);
    };
  }, [settingsLoaded, settings.autoUpdate]);

  const navigate = useCallback((view: ViewId, params?: RouteParams) => {
    navigateTo(view, params ?? {});
  }, []);

  const openProject = useCallback((projectId: string) => {
    navigateTo("projects", { projectId });
  }, []);

  const clearPendingProject = useCallback(() => {
    clearRouteParams(["projectId"]);
  }, []);

  const openTask = useCallback((taskId: string) => {
    navigateTo("tasks", { taskId });
  }, []);

  const clearPendingTask = useCallback(() => {
    clearRouteParams(["taskId"]);
  }, []);

  const openSession = useCallback((sessionId: string) => {
    navigateTo("sessions", { tab: "contexts", contextId: sessionId });
  }, []);

  const clearPendingSession = useCallback(() => {
    clearRouteParams(["contextId"]);
  }, []);

  const openTutorial = useCallback(
    (toolId: string, name: string, anchor?: string | null) => {
      tutorialNamesRef.current.set(toolId, name);
      navigateTo("tutorials", {
        toolId,
        ...(anchor ? { anchor } : {}),
      });
    },
    [],
  );

  const clearPendingTutorial = useCallback(() => {
    clearRouteParams(["toolId", "anchor"]);
  }, []);

  // 深链字段由同一路由 store 派生（兼容 Stage 4 前各页面对 pending* 的消费）。
  const pendingProjectId =
    route.view === "projects" ? (route.params.projectId ?? null) : null;
  const pendingTaskId =
    route.view === "tasks" ? (route.params.taskId ?? null) : null;
  const pendingSessionId =
    route.view === "sessions" ? (route.params.contextId ?? null) : null;
  const pendingTutorial = useMemo(() => {
    if (route.view !== "tutorials" || !route.params.toolId) {
      return null;
    }
    const toolId = route.params.toolId;
    return {
      toolId,
      name:
        tutorialNamesRef.current.get(toolId) ??
        getTutorial(toolId)?.toolName ??
        toolId,
      anchor: route.params.anchor ?? null,
    };
  }, [route]);

  /** 将设置写入 SQLite；失败时保留现有设置并提示。 */
  const persistSettings = useCallback(async (patch: Partial<AppSettings>) => {
    const next = { ...settingsRef.current, ...patch };
    setSettings(next);
    if (!isDesktopRuntime()) {
      return;
    }
    try {
      const saved = await updateSettings(next);
      setSettings(saved);
      setSettingsError(null);
    } catch (cause) {
      setSettingsError(toErrorMessage(cause, t("error.saveSettings")));
    }
  }, []);

  const setDefaultProjectFolder = useCallback(
    (folder: string | null) => {
      void persistSettings({ defaultProjectFolder: folder });
    },
    [persistSettings],
  );

  const setShowLastContextOnStartup = useCallback(
    (value: boolean) => {
      void persistSettings({ showLastContextOnStartup: value });
    },
    [persistSettings],
  );

  const setAutoRestoreLastContext = useCallback(
    (value: boolean) => {
      void persistSettings({ autoRestoreLastContext: value });
    },
    [persistSettings],
  );

  const setAutoUpdate = useCallback(
    (value: boolean) => {
      void persistSettings({ autoUpdate: value });
    },
    [persistSettings],
  );

  const setLanguage = useCallback(
    (locale: Locale) => {
      setLanguageState(locale);
      setActiveLocale(locale);
      persistLanguage(locale);
      void persistSettings({ language: locale });
    },
    [persistSettings],
  );

  const toggleSidebar = useCallback(() => {
    setSidebarCollapsed((prev) => {
      const next = !prev;
      writePreference(SIDEBAR_STORAGE_KEY, next ? "1" : "0");
      return next;
    });
  }, []);

  const openAbout = useCallback(() => setAboutOpen(true), []);
  const closeAbout = useCallback(() => setAboutOpen(false), []);
  const clearSettingsError = useCallback(() => setSettingsError(null), []);

  const value = useMemo<AppContextValue>(
    () => ({
      activeView,
      navigate,
      openProject,
      pendingProjectId,
      clearPendingProject,
      openTask,
      pendingTaskId,
      clearPendingTask,
      openSession,
      pendingSessionId,
      clearPendingSession,
      openTutorial,
      pendingTutorial,
      clearPendingTutorial,
      sidebarCollapsed,
      toggleSidebar,
      settings,
      settingsLoaded,
      defaultProjectFolder: settings.defaultProjectFolder,
      setDefaultProjectFolder,
      showLastContextOnStartup: settings.showLastContextOnStartup,
      setShowLastContextOnStartup,
      autoRestoreLastContext: settings.autoRestoreLastContext,
      setAutoRestoreLastContext,
      autoUpdate: settings.autoUpdate,
      setAutoUpdate,
      language,
      setLanguage,
      settingsError,
      clearSettingsError,
      aboutOpen,
      openAbout,
      closeAbout,
    }),
    [
      activeView,
      navigate,
      openProject,
      pendingProjectId,
      clearPendingProject,
      openTask,
      pendingTaskId,
      clearPendingTask,
      openSession,
      pendingSessionId,
      clearPendingSession,
      openTutorial,
      pendingTutorial,
      clearPendingTutorial,
      sidebarCollapsed,
      toggleSidebar,
      settings,
      settingsLoaded,
      setDefaultProjectFolder,
      setShowLastContextOnStartup,
      setAutoRestoreLastContext,
      setAutoUpdate,
      language,
      setLanguage,
      settingsError,
      clearSettingsError,
      aboutOpen,
      openAbout,
      closeAbout,
    ],
  );

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
}

export function useApp(): AppContextValue {
  const context = useContext(AppContext);
  if (!context) {
    throw new Error("useApp 必须在 AppProvider 内部使用。");
  }
  return context;
}
