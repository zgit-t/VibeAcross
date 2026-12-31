import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  MAIN_ROUTE_STORAGE_KEY,
  clearRouteParams,
  createRoute,
  getRoute,
  navigateTo,
  parseRoute,
  patchRouteParams,
  readStoredRoute,
  resetRouteForTests,
  setRoute,
  subscribeRoute,
} from "./navigation";

beforeEach(() => {
  resetRouteForTests();
  window.sessionStorage.clear();
  resetRouteForTests();
});

afterEach(() => {
  resetRouteForTests();
  window.sessionStorage.clear();
});

describe("导航 store：路由解析与容错", () => {
  it("空值 / 非法 JSON / 未知视图回落 home", () => {
    expect(parseRoute(null)).toEqual({ view: "home", params: {} });
    expect(parseRoute("not-json")).toEqual({ view: "home", params: {} });
    expect(parseRoute(JSON.stringify({ view: "unknown", params: {} }))).toEqual(
      { view: "home", params: {} },
    );
  });

  it("兼容旧深链 overview → home，且 home 不保留参数", () => {
    expect(
      parseRoute(JSON.stringify({ view: "overview", params: { q: "x" } })),
    ).toEqual({ view: "home", params: {} });
  });

  it("只保留当前视图合法参数，丢弃未知键、空值与越界枚举", () => {
    const route = parseRoute(
      JSON.stringify({
        view: "projects",
        params: {
          projectId: " p-1 ",
          layout: "grid",
          fav: "1",
          sort: "name",
          unknown: "x",
          q: "  ",
          tab: "contexts",
        },
      }),
    );
    expect(route).toEqual({
      view: "projects",
      params: { projectId: "p-1", layout: "grid", fav: "1", sort: "name" },
    });

    expect(
      parseRoute(
        JSON.stringify({
          view: "projects",
          params: { layout: "board", fav: "0" },
        }),
      ),
    ).toEqual({ view: "projects", params: {} });

    expect(
      createRoute("sessions", { tab: "ai", contextId: "c-1", projectId: "p-1" }),
    ).toEqual({
      view: "sessions",
      params: { tab: "ai", contextId: "c-1", projectId: "p-1" },
    });
    expect(createRoute("sessions", { tab: "bad" }).params).toEqual({});
  });
});

describe("导航 store：写入、持久化与订阅", () => {
  it("navigateTo 写入路由并持久化到 sessionStorage，通知订阅者", () => {
    const seen: string[] = [];
    const unsubscribe = subscribeRoute(() => seen.push(getRoute().view));
    navigateTo("projects", { projectId: "p-1" });
    expect(getRoute()).toEqual({
      view: "projects",
      params: { projectId: "p-1" },
    });
    expect(
      JSON.parse(
        window.sessionStorage.getItem(MAIN_ROUTE_STORAGE_KEY) ?? "{}",
      ),
    ).toEqual({ view: "projects", params: { projectId: "p-1" } });
    expect(seen).toEqual(["projects"]);
    unsubscribe();
  });

  it("裸导航清除旧参数（聚焦项目规则）", () => {
    navigateTo("projects", { projectId: "p-1" });
    navigateTo("projects");
    expect(getRoute()).toEqual({ view: "projects", params: {} });
  });

  it("内容未变化时不重复通知", () => {
    navigateTo("tasks", { taskId: "t-1" });
    let calls = 0;
    const unsubscribe = subscribeRoute(() => {
      calls += 1;
    });
    setRoute({ view: "tasks", params: { taskId: "t-1" } });
    expect(calls).toBe(0);
    unsubscribe();
  });

  it("patchRouteParams 合并参数，clearRouteParams 只移除指定键", () => {
    navigateTo("sessions", { tab: "contexts", contextId: "c-1" });
    patchRouteParams({ q: "abc" });
    expect(getRoute().params).toEqual({
      tab: "contexts",
      contextId: "c-1",
      q: "abc",
    });
    clearRouteParams(["contextId"]);
    expect(getRoute()).toEqual({
      view: "sessions",
      params: { tab: "contexts", q: "abc" },
    });
  });

  it("readStoredRoute 从 sessionStorage 恢复（刷新场景）", () => {
    window.sessionStorage.setItem(
      MAIN_ROUTE_STORAGE_KEY,
      JSON.stringify({ view: "settings", params: { section: "appearance" } }),
    );
    expect(readStoredRoute()).toEqual({
      view: "settings",
      params: { section: "appearance" },
    });
  });
});
