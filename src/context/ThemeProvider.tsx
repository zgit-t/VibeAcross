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
import { emit, listen } from "@tauri-apps/api/event";
import { isDesktopRuntime, toErrorMessage } from "../services/backend";
import { getSettings, updateSettings } from "../services/settings";
import { t } from "../i18n/translate";
import {
  THEME_STORAGE_KEY,
  applyTheme,
  getSystemTheme,
  isDarkTheme,
  normalizeThemeMode,
  persistThemeMode,
  readStoredThemeMode,
  resolveTheme,
} from "./theme";
import type { ResolvedTheme, SystemTheme, ThemeMode } from "../types/navigation";

/** 跨窗口主题变更事件（契约：只传规范主题 ID 与来源窗口 label）。 */
export const THEME_CHANGED_EVENT = "vibeacross://theme-changed";

interface ThemeChangedPayload {
  theme?: unknown;
  source?: unknown;
}

export interface ThemeContextValue {
  /** 当前主题模式（7 值规范 ID）。 */
  mode: ThemeMode;
  /** 当前生效的色板 ID（6 值）。 */
  resolved: ResolvedTheme;
  /** 生效色板是否为深色。 */
  isDark: boolean;
  /** 切换主题：乐观应用 → 写库 → 广播；保存失败时回滚。 */
  setMode: (mode: ThemeMode) => Promise<void>;
  /** 最近一次保存失败的提示；成功后清空。 */
  error: string | null;
}

const ThemeContext = createContext<ThemeContextValue | null>(null);

/** 当前窗口 label（Tauri 宿主注入）；非桌面环境回退 `main`。 */
export function currentWindowLabel(): string {
  if (typeof window === "undefined") {
    return "main";
  }
  const internals = (
    window as unknown as {
      __TAURI_INTERNALS__?: {
        metadata?: { currentWindow?: { label?: string } };
      };
    }
  ).__TAURI_INTERNALS__;
  return internals?.metadata?.currentWindow?.label ?? "main";
}

/**
 * 主题单一实现（D1.8 / N3）：
 * - 初始值取 localStorage 规范值，挂载后从 SQLite 读取并校正；
 * - 监听系统明暗（`system` 模式实时解析）、`storage`（同源窗口缓存同步）
 *   与 `vibeacross://theme-changed`（跨窗口，忽略自身来源，不写库、不回发）；
 * - 切换时先乐观更新界面与缓存，保存失败回滚全部状态。
 */
export function ThemeProvider({ children }: { children: ReactNode }) {
  const [mode, setModeState] = useState<ThemeMode>(readStoredThemeMode);
  const [systemTheme, setSystemTheme] = useState<SystemTheme>(getSystemTheme);
  const [error, setError] = useState<string | null>(null);
  const modeRef = useRef(mode);
  modeRef.current = mode;

  const resolved = resolveTheme(mode, systemTheme);

  // 同步 DOM 属性：data-theme（6 值色板）+ data-theme-mode（7 值模式）。
  useEffect(() => {
    applyTheme(resolved, mode);
  }, [resolved, mode]);

  // 系统明暗变化：仅影响 system 模式的解析结果。
  useEffect(() => {
    if (typeof window === "undefined" || !window.matchMedia) {
      return;
    }
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const handleChange = (event: MediaQueryListEvent) => {
      setSystemTheme(event.matches ? "dark" : "light");
    };
    media.addEventListener("change", handleChange);
    return () => media.removeEventListener("change", handleChange);
  }, []);

  const applyIncomingMode = useCallback((next: ThemeMode) => {
    modeRef.current = next;
    setModeState(next);
  }, []);

  // 启动后从 SQLite 校正主题（严格读取已在后端规范化；不回写数据库）。
  useEffect(() => {
    if (!isDesktopRuntime()) {
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const loaded = await getSettings();
        if (cancelled) {
          return;
        }
        const stored = normalizeThemeMode(loaded.theme);
        if (stored !== modeRef.current) {
          applyIncomingMode(stored);
          persistThemeMode(stored);
        }
      } catch {
        // 读取失败时保留 localStorage 中的主题作为回退，不影响启动。
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [applyIncomingMode]);

  // 跨窗口主题同步：接收 theme-changed 与 storage 事件；不写库、不回发。
  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }
    const handleStorage = (event: StorageEvent) => {
      if (event.key !== THEME_STORAGE_KEY) {
        return;
      }
      const next = normalizeThemeMode(event.newValue);
      if (next !== modeRef.current) {
        applyIncomingMode(next);
      }
    };
    window.addEventListener("storage", handleStorage);

    let cancelled = false;
    let unlisten: (() => void) | undefined;
    if (isDesktopRuntime()) {
      void listen<ThemeChangedPayload>(THEME_CHANGED_EVENT, (event) => {
        const payload = event.payload;
        if (!payload || typeof payload.theme !== "string") {
          return;
        }
        const source = typeof payload.source === "string" ? payload.source : "";
        if (source === currentWindowLabel()) {
          return;
        }
        const next = normalizeThemeMode(payload.theme);
        if (next !== modeRef.current) {
          applyIncomingMode(next);
          persistThemeMode(next);
        }
      })
        .then((fn) => {
          if (cancelled) {
            fn();
          } else {
            unlisten = fn;
          }
        })
        .catch(() => undefined);
    }

    return () => {
      cancelled = true;
      unlisten?.();
      window.removeEventListener("storage", handleStorage);
    };
  }, [applyIncomingMode]);

  const setMode = useCallback(async (rawMode: ThemeMode) => {
    const next = normalizeThemeMode(rawMode);
    const previous = modeRef.current;
    if (next === previous) {
      return;
    }
    // 乐观应用：界面与本地缓存先切换。
    applyIncomingMode(next);
    persistThemeMode(next);
    setError(null);
    if (!isDesktopRuntime()) {
      return;
    }
    try {
      // 读取完整设置后仅替换 theme，避免覆盖其它字段（N3 §4.4）。
      const current = await getSettings();
      const saved = await updateSettings({ ...current, theme: next });
      const canonical = normalizeThemeMode(saved.theme ?? next);
      if (canonical !== modeRef.current) {
        applyIncomingMode(canonical);
        persistThemeMode(canonical);
      }
      await emit(THEME_CHANGED_EVENT, {
        theme: canonical,
        source: currentWindowLabel(),
      }).catch(() => undefined);
    } catch (cause) {
      // 保存失败：回滚主题与本地缓存。
      applyIncomingMode(previous);
      persistThemeMode(previous);
      setError(toErrorMessage(cause, t("error.saveSettings")));
    }
  }, [applyIncomingMode]);

  const value = useMemo<ThemeContextValue>(
    () => ({
      mode,
      resolved,
      isDark: isDarkTheme(resolved),
      setMode,
      error,
    }),
    [mode, resolved, setMode, error],
  );

  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export function useTheme(): ThemeContextValue {
  const context = useContext(ThemeContext);
  if (!context) {
    throw new Error("useTheme 必须在 ThemeProvider 内部使用。");
  }
  return context;
}
