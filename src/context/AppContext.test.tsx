import { act, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { AppProvider, useApp } from "./AppContext";
import { getRoute, resetRouteForTests } from "./navigation";

let api: ReturnType<typeof useApp> | null = null;

function Probe() {
  api = useApp();
  return (
    <div>
      <span data-testid="view">{api.activeView}</span>
      <span data-testid="pending">{api.pendingProjectId ?? "none"}</span>
      <span data-testid="pending-session">
        {api.pendingSessionId ?? "none"}
      </span>
      <span data-testid="pending-tutorial">
        {api.pendingTutorial
          ? `${api.pendingTutorial.toolId}|${api.pendingTutorial.name}|${
              api.pendingTutorial.anchor ?? ""
            }`
          : "none"}
      </span>
    </div>
  );
}

function renderProbe() {
  return render(
    <AppProvider>
      <Probe />
    </AppProvider>,
  );
}

beforeEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

describe("AppContext 项目深链（BUG-04）", () => {
  it("openProject 切换到 Projects 并记录待打开项目", () => {
    renderProbe();
    act(() => api!.openProject("p-1"));
    expect(screen.getByTestId("view")).toHaveTextContent("projects");
    expect(screen.getByTestId("pending")).toHaveTextContent("p-1");
    expect(getRoute()).toEqual({
      view: "projects",
      params: { projectId: "p-1" },
    });
  });

  it("clearPendingProject 清除待打开项目", () => {
    renderProbe();
    act(() => api!.openProject("p-2"));
    act(() => api!.clearPendingProject());
    expect(screen.getByTestId("pending")).toHaveTextContent("none");
  });

  it("navigate 会清除待打开项目", () => {
    renderProbe();
    act(() => api!.openProject("p-3"));
    act(() => api!.navigate("tools"));
    expect(screen.getByTestId("view")).toHaveTextContent("tools");
    expect(screen.getByTestId("pending")).toHaveTextContent("none");
    expect(getRoute()).toEqual({ view: "tools", params: {} });
  });

  it("openSession 写入 sessions?tab=contexts&contextId 深链", () => {
    renderProbe();
    act(() => api!.openSession("c-1"));
    expect(getRoute()).toEqual({
      view: "sessions",
      params: { tab: "contexts", contextId: "c-1" },
    });
    expect(screen.getByTestId("pending-session")).toHaveTextContent("c-1");
    act(() => api!.clearPendingSession());
    expect(screen.getByTestId("pending-session")).toHaveTextContent("none");
    expect(getRoute()).toEqual({
      view: "sessions",
      params: { tab: "contexts" },
    });
  });

  it("openTutorial 写入 tutorials?toolId&anchor 并保留名称供提示", () => {
    renderProbe();
    act(() => api!.openTutorial("claude-code", "Claude Code", "install"));
    expect(getRoute()).toEqual({
      view: "tutorials",
      params: { toolId: "claude-code", anchor: "install" },
    });
    expect(screen.getByTestId("pending-tutorial")).toHaveTextContent(
      "claude-code|Claude Code|install",
    );
    act(() => api!.clearPendingTutorial());
    expect(screen.getByTestId("pending-tutorial")).toHaveTextContent("none");
    expect(getRoute()).toEqual({ view: "tutorials", params: {} });
  });
});
