/** 应用内页面（视图）标识。 */
export type ViewId =
  | "overview"
  | "projects"
  | "tools"
  | "tutorials"
  | "tasks"
  | "sessions"
  | "settings";

/** 主题模式（7 值）：6 套显式色板 + `system`（跟随系统，不单独定义色板）。 */
export type ThemeMode =
  | "midnight"
  | "cloud"
  | "aurora"
  | "mint"
  | "sunset"
  | "oled"
  | "system";

/** 实际生效的色板 ID（6 套显式主题之一；`system` 解析后的结果）。 */
export type ResolvedTheme =
  | "midnight"
  | "cloud"
  | "aurora"
  | "mint"
  | "sunset"
  | "oled";

/** 系统明暗偏好（仅用于解析 `system` 模式）。 */
export type SystemTheme = "light" | "dark";
