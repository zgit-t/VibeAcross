/** 应用内页面（视图）标识（D1.3：7 个页面；旧 `overview` 由导航 store 归一化为 `home`）。 */
export type ViewId =
  | "home"
  | "projects"
  | "sessions"
  | "tasks"
  | "tools"
  | "tutorials"
  | "settings";

/** 路由参数（D1.3 §3.1；仅允许对应视图的键，非法值由导航 store 丢弃）。 */
export interface RouteParams {
  projectId?: string;
  taskId?: string;
  toolId?: string;
  contextId?: string;
  sessionId?: string;
  tab?: string;
  q?: string;
  sort?: string;
  layout?: string;
  fav?: string;
  new?: string;
  status?: string;
  priority?: string;
  view?: string;
  anchor?: string;
  section?: string;
  autodetect?: string;
}

/** 主窗口路由状态 = 视图 + 参数。 */
export interface RouteState {
  view: ViewId;
  params: RouteParams;
}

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
