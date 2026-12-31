import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AppProvider } from "../../context/AppContext";
import {
  PageActionProvider,
  useRegisterPageAction,
} from "../../context/PageActionContext";
import { navigateTo, resetRouteForTests } from "../../context/navigation";
import { I18nProvider } from "../../i18n";
import { CommandBar } from "./CommandBar";

const PRIMARY_ACTION = <button type="button">添加项目</button>;
const SECONDARY_ACTION = <button type="button">刷新</button>;

function PageWithActions() {
  useRegisterPageAction("primary", PRIMARY_ACTION);
  useRegisterPageAction("secondary", SECONDARY_ACTION);
  return null;
}

function renderBar(onOpenPalette = vi.fn()) {
  render(
    <AppProvider>
      <I18nProvider>
        <PageActionProvider>
          <CommandBar onOpenPalette={onOpenPalette} />
          <PageWithActions />
        </PageActionProvider>
      </I18nProvider>
    </AppProvider>,
  );
  return { onOpenPalette };
}

beforeEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

afterEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

describe("CommandBar", () => {
  it("面包屑随路由显示分组与页面", () => {
    navigateTo("projects");
    renderBar();
    const breadcrumb = screen.getByRole("navigation", { name: "当前位置" });
    expect(breadcrumb).toHaveTextContent("工作");
    expect(breadcrumb).toHaveTextContent("项目");

    act(() => {
      navigateTo("settings", { section: "appearance" });
    });
    expect(breadcrumb).toHaveTextContent("系统");
    expect(breadcrumb).toHaveTextContent("设置");
  });

  it("命令面板触发器回调 onOpenPalette", () => {
    const { onOpenPalette } = renderBar();
    fireEvent.click(screen.getByRole("button", { name: "打开命令面板" }));
    expect(onOpenPalette).toHaveBeenCalledTimes(1);
  });

  it("页面注册的主操作与次要操作渲染在动作槽", () => {
    renderBar();
    const banner = screen.getByRole("banner");
    expect(
      within(banner).getByRole("button", { name: "添加项目" }),
    ).toBeInTheDocument();
    expect(
      within(banner).getByRole("button", { name: "刷新" }),
    ).toBeInTheDocument();
  });
});
