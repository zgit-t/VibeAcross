import { readPreference, writePreference } from "../services/preferences";
import type { ResolvedTheme, SystemTheme, ThemeMode } from "../types/navigation";

/**
 * 主题解析与 DOM 应用（D1.8 冻结规范 / N3 契约）。
 *
 * - 规范 7 值：6 套显式色板 + `system`；`system` 不单独定义色板（浅色→cloud，深色→midnight）。
 * - `data-theme` 只取 6 个色板 ID 之一；`data-theme-mode` 取 7 值模式。
 * - 旧值兼容：`light → cloud`、`dark → midnight`；未知/空白值回退 `system`。
 */
export const THEME_STORAGE_KEY = "vibeacross.theme";

/** 6 套显式色板 ID。 */
export const EXPLICIT_THEME_MODES: readonly ResolvedTheme[] = [
  "midnight",
  "cloud",
  "aurora",
  "mint",
  "sunset",
  "oled",
];

/** 规范 7 值主题模式。 */
export const THEME_MODES: readonly ThemeMode[] = [
  ...EXPLICIT_THEME_MODES,
  "system",
];

/** 深色色板（用于 `color-scheme` 与外围样式判断）。 */
const DARK_THEMES: readonly ResolvedTheme[] = ["midnight", "aurora", "oled"];

const DARK_QUERY = "(prefers-color-scheme: dark)";

/** 读取系统当前明暗偏好；非浏览器环境回退深色。 */
export function getSystemTheme(): SystemTheme {
  if (typeof window === "undefined" || !window.matchMedia) {
    return "dark";
  }
  return window.matchMedia(DARK_QUERY).matches ? "dark" : "light";
}

/** 7 值判断。 */
export function isThemeMode(value: unknown): value is ThemeMode {
  return (
    typeof value === "string" &&
    (THEME_MODES as readonly string[]).includes(value)
  );
}

/**
 * 归一化任意输入为规范主题模式（与后端写入规范化一致）：
 * 去首尾空白、大小写不敏感；`light → cloud`、`dark → midnight`；
 * 缺失、空白或其它非法值回退 `system`。
 */
export function normalizeThemeMode(value: string | null | undefined): ThemeMode {
  if (!value) {
    return "system";
  }
  const normalized = value.trim().toLowerCase();
  if (normalized === "light") {
    return "cloud";
  }
  if (normalized === "dark") {
    return "midnight";
  }
  return isThemeMode(normalized) ? normalized : "system";
}

/** 读取本地缓存的主题模式（已归一化）。 */
export function readStoredThemeMode(): ThemeMode {
  return normalizeThemeMode(readPreference(THEME_STORAGE_KEY));
}

/** 将主题模式解析为实际生效的色板 ID。 */
export function resolveTheme(
  mode: ThemeMode,
  systemTheme: SystemTheme = getSystemTheme(),
): ResolvedTheme {
  if (mode === "system") {
    return systemTheme === "dark" ? "midnight" : "cloud";
  }
  return mode;
}

/** 是否为深色色板。 */
export function isDarkTheme(theme: ResolvedTheme): boolean {
  return DARK_THEMES.includes(theme);
}

/**
 * 将解析结果写入 `<html>`：`data-theme` 为 6 个色板 ID 之一，
 * `data-theme-mode` 为 7 值模式（`system` 时保持 `system`）。
 */
export function applyTheme(theme: ResolvedTheme, mode: ThemeMode): void {
  if (typeof document === "undefined") {
    return;
  }
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.dataset.themeMode = mode;
}

/** 在应用挂载前同步应用一次主题，减少首帧闪烁。 */
export function applyInitialTheme(): void {
  const mode = readStoredThemeMode();
  applyTheme(resolveTheme(mode, getSystemTheme()), mode);
}

/** 持久化主题模式（只写规范 ID）。 */
export function persistThemeMode(mode: ThemeMode): void {
  writePreference(THEME_STORAGE_KEY, normalizeThemeMode(mode));
}
