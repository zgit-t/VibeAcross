import { useSyncExternalStore } from "react";
import type { RouteParams, RouteState, ViewId } from "../types/navigation";

/** 主窗口路由持久化键（D1.3 §3.1，sessionStorage）。 */
export const MAIN_ROUTE_STORAGE_KEY = "vibeacross.route.main";

export const ROUTE_VIEWS: readonly ViewId[] = [
  "home",
  "projects",
  "sessions",
  "tasks",
  "tools",
  "tutorials",
  "settings",
];

/** 旧深链 / 旧视图名映射（`overview` → `home`）。 */
const LEGACY_VIEW_MAP: Record<string, ViewId> = {
  overview: "home",
};

/** 每个视图允许出现在路由中的参数（D1.3 §3.1 参数表）。 */
const ALLOWED_PARAMS: Record<ViewId, readonly (keyof RouteParams)[]> = {
  home: [],
  projects: ["projectId", "q", "sort", "layout", "fav"],
  sessions: [
    "tab",
    "projectId",
    "toolId",
    "sessionId",
    "contextId",
    "q",
    "sort",
    "new",
  ],
  tasks: ["projectId", "taskId", "status", "priority", "view", "q"],
  tools: ["toolId", "status", "q", "autodetect"],
  tutorials: ["toolId", "anchor", "q"],
  settings: ["section"],
};

/** 取值受限的枚举参数；越界值按「忽略该参数」处理。 */
const ENUM_VALUES: Partial<Record<keyof RouteParams, readonly string[]>> = {
  tab: ["ai", "contexts"],
  layout: ["list", "grid"],
  view: ["list", "board"],
  fav: ["1"],
  new: ["1"],
  autodetect: ["1"],
};

const ENUM_PARAMS_BY_VIEW: Partial<
  Record<ViewId, Partial<Record<keyof RouteParams, readonly string[]>>>
> = {
  projects: { layout: ["list", "grid"], fav: ["1"] },
  sessions: { tab: ["ai", "contexts"], new: ["1"] },
  tasks: { view: ["list", "board"] },
  tools: { autodetect: ["1"] },
};

const EMPTY_ROUTE: RouteState = { view: "home", params: {} };

/** 归一化视图名；未知值回落 `home`，兼容旧 `overview`。 */
export function normalizeView(value: unknown): ViewId {
  if (typeof value !== "string") {
    return "home";
  }
  const mapped = LEGACY_VIEW_MAP[value] ?? value;
  return (ROUTE_VIEWS as readonly string[]).includes(mapped)
    ? (mapped as ViewId)
    : "home";
}

/** 仅保留当前视图合法且非空的参数；越界枚举与非法类型丢弃。 */
export function sanitizeParams(
  view: ViewId,
  raw: unknown,
): RouteParams {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
    return {};
  }
  const source = raw as Record<string, unknown>;
  const params: RouteParams = {};
  for (const key of ALLOWED_PARAMS[view]) {
    const value = source[key];
    if (typeof value !== "string") {
      continue;
    }
    const trimmed = value.trim();
    if (!trimmed) {
      continue;
    }
    const allowedValues =
      ENUM_PARAMS_BY_VIEW[view]?.[key] ?? ENUM_VALUES[key];
    if (allowedValues && !allowedValues.includes(trimmed)) {
      continue;
    }
    params[key] = trimmed;
  }
  return params;
}

export function createRoute(
  view: ViewId,
  params: RouteParams = {},
): RouteState {
  return { view, params: sanitizeParams(view, params) };
}

/** 解析持久化的路由 JSON；任何异常或未知视图都回落 `home`，不抛错。 */
export function parseRoute(raw: string | null | undefined): RouteState {
  if (!raw) {
    return EMPTY_ROUTE;
  }
  try {
    const parsed = JSON.parse(raw) as { view?: unknown; params?: unknown };
    if (!parsed || typeof parsed !== "object") {
      return EMPTY_ROUTE;
    }
    const view = normalizeView(parsed.view);
    return { view, params: sanitizeParams(view, parsed.params) };
  } catch {
    return EMPTY_ROUTE;
  }
}

export function serializeRoute(route: RouteState): string {
  return JSON.stringify({ view: route.view, params: route.params });
}

function getSessionStorage(): Storage | null {
  try {
    return typeof window !== "undefined" ? window.sessionStorage : null;
  } catch {
    return null;
  }
}

export function readStoredRoute(): RouteState {
  const storage = getSessionStorage();
  if (!storage) {
    return EMPTY_ROUTE;
  }
  try {
    return parseRoute(storage.getItem(MAIN_ROUTE_STORAGE_KEY));
  } catch {
    return EMPTY_ROUTE;
  }
}

export function persistRoute(route: RouteState): void {
  const storage = getSessionStorage();
  if (!storage) {
    return;
  }
  try {
    storage.setItem(MAIN_ROUTE_STORAGE_KEY, serializeRoute(route));
  } catch {
    // 存储不可用时保留内存中的当前路由即可。
  }
}

function routesEqual(a: RouteState, b: RouteState): boolean {
  if (a.view !== b.view) {
    return false;
  }
  const aKeys = Object.keys(a.params) as (keyof RouteParams)[];
  const bKeys = Object.keys(b.params) as (keyof RouteParams)[];
  if (aKeys.length !== bKeys.length) {
    return false;
  }
  return aKeys.every((key) => a.params[key] === b.params[key]);
}

let currentRoute: RouteState = readStoredRoute();
const listeners = new Set<() => void>();

export function getRoute(): RouteState {
  return currentRoute;
}

export function subscribeRoute(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** 写入路由：归一化 + 持久化 + 通知订阅者；内容未变化时不触发通知。 */
export function setRoute(next: RouteState): void {
  const view = normalizeView(next.view);
  const normalized = createRoute(view, next.params);
  if (routesEqual(currentRoute, normalized)) {
    return;
  }
  currentRoute = normalized;
  persistRoute(currentRoute);
  listeners.forEach((listener) => listener());
}

/** 切换视图：未传参数的导航为裸路由（不继承旧参数，D1.3 §7.2）。 */
export function navigateTo(view: ViewId, params: RouteParams = {}): void {
  setRoute({ view, params });
}

/** 合并参数到当前视图（仅保留该视图合法参数）。 */
export function patchRouteParams(patch: RouteParams): void {
  setRoute({
    view: currentRoute.view,
    params: { ...currentRoute.params, ...patch },
  });
}

/** 清除当前路由中的指定参数（不存在时不写入、不通知）。 */
export function clearRouteParams(keys: readonly (keyof RouteParams)[]): void {
  const hasAny = keys.some((key) => currentRoute.params[key] !== undefined);
  if (!hasAny) {
    return;
  }
  const next: RouteParams = { ...currentRoute.params };
  for (const key of keys) {
    delete next[key];
  }
  setRoute({ view: currentRoute.view, params: next });
}

/** 订阅当前路由（主窗口）。 */
export function useRoute(): RouteState {
  return useSyncExternalStore(subscribeRoute, getRoute, getRoute);
}

/** 仅用于测试：直接把内存与 sessionStorage 重置为 home。 */
export function resetRouteForTests(): void {
  currentRoute = EMPTY_ROUTE;
  persistRoute(currentRoute);
  listeners.forEach((listener) => listener());
}
