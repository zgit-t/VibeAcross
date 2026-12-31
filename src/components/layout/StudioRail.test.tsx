import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { AppProvider, useApp } from "../../context/AppContext";
import { I18nProvider } from "../../i18n";
import { getRoute, resetRouteForTests } from "../../context/navigation";
import { StudioRail } from "./StudioRail";

function AboutProbe() {
  const { aboutOpen } = useApp();
  return <span data-testid="about-open">{String(aboutOpen)}</span>;
}

function renderRail() {
  return render(
    <AppProvider>
      <I18nProvider>
        <StudioRail />
        <AboutProbe />
      </I18nProvider>
    </AppProvider>,
  );
}

beforeEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
  window.localStorage.setItem("vibeacross.sidebarCollapsed", "0");
});

afterEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

describe("StudioRail", () => {
  it("按三组渲染 7 个页面、关于与折叠按钮", () => {
    renderRail();
    for (const name of ["工作台", "项目", "会话", "任务", "工具", "教程", "设置", "关于"]) {
      expect(screen.getByRole("button", { name })).toBeInTheDocument();
    }
    expect(screen.getByRole("navigation", { name: "主导航" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "工作台" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  it("点击导航切换视图并更新选中态", () => {
    renderRail();
    fireEvent.click(screen.getByRole("button", { name: "项目" }));
    expect(getRoute()).toEqual({ view: "projects", params: {} });
    expect(screen.getByRole("button", { name: "项目" })).toHaveAttribute(
      "aria-current",
      "page",
    );
    expect(screen.getByRole("button", { name: "工作台" })).not.toHaveAttribute(
      "aria-current",
    );
  });

  it("折叠状态写入 localStorage 并切换标签", () => {
    const { container } = renderRail();
    const rail = container.querySelector("aside") as HTMLElement;
    expect(rail).toHaveAttribute("data-collapsed", "false");

    fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
    expect(rail).toHaveAttribute("data-collapsed", "true");
    expect(window.localStorage.getItem("vibeacross.sidebarCollapsed")).toBe("1");

    fireEvent.click(screen.getByRole("button", { name: "展开侧边栏" }));
    expect(rail).toHaveAttribute("data-collapsed", "false");
    expect(window.localStorage.getItem("vibeacross.sidebarCollapsed")).toBe("0");
  });

  it("关于入口打开关于对话框状态", () => {
    renderRail();
    expect(screen.getByTestId("about-open")).toHaveTextContent("false");
    fireEvent.click(screen.getByRole("button", { name: "关于" }));
    expect(screen.getByTestId("about-open")).toHaveTextContent("true");
  });
});
