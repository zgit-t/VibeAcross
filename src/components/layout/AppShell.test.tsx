import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AppProvider } from "../../context/AppContext";
import { navigateTo, resetRouteForTests } from "../../context/navigation";
import { I18nProvider } from "../../i18n";
import { AppShell } from "./AppShell";

vi.mock("./StudioRail", () => ({
  StudioRail: () => <div data-testid="rail" />,
}));

vi.mock("./CommandBar", () => ({
  CommandBar: ({ onOpenPalette }: { onOpenPalette: () => void }) => (
    <button type="button" onClick={onOpenPalette}>
      open-palette
    </button>
  ),
}));

vi.mock("../../features/search/CommandPalette", () => ({
  CommandPalette: ({
    open,
    onClose,
  }: {
    open: boolean;
    onClose: () => void;
  }) =>
    open ? (
      <div role="dialog" aria-label="palette">
        <button type="button" onClick={onClose}>
          close-palette
        </button>
      </div>
    ) : null,
}));

vi.mock("../AboutDialog", () => ({ AboutDialog: () => null }));
vi.mock("../../features/update/UpdateReadyDialog", () => ({
  UpdateReadyDialog: () => null,
}));

vi.mock("../../pages/OverviewPage", () => ({
  OverviewPage: () => <div data-testid="page-home">home</div>,
}));
vi.mock("../../pages/ProjectsPage", () => ({
  ProjectsPage: () => <div data-testid="page-projects">projects</div>,
}));
vi.mock("../../pages/SessionsPage", () => ({
  SessionsPage: () => <div data-testid="page-sessions">sessions</div>,
}));
vi.mock("../../pages/TasksPage", () => ({
  TasksPage: () => <div data-testid="page-tasks">tasks</div>,
}));
vi.mock("../../pages/ToolsPage", () => ({
  ToolsPage: () => <div data-testid="page-tools">tools</div>,
}));
vi.mock("../../pages/TutorialsPage", () => ({
  TutorialsPage: () => <div data-testid="page-tutorials">tutorials</div>,
}));
vi.mock("../../pages/SettingsPage", () => ({
  SettingsPage: () => <div data-testid="page-settings">settings</div>,
}));

function renderShell() {
  return render(
    <AppProvider>
      <I18nProvider>
        <AppShell />
      </I18nProvider>
    </AppProvider>,
  );
}

beforeEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

afterEach(() => {
  resetRouteForTests();
  window.localStorage.clear();
});

describe("AppShell", () => {
  it("按路由渲染页面并提供跳到主内容链接", () => {
    renderShell();
    expect(screen.getByTestId("rail")).toBeInTheDocument();
    expect(screen.getByTestId("page-home")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "跳到主内容" })).toHaveAttribute(
      "href",
      "#main-content",
    );
    expect(document.getElementById("main-content")).toBeInTheDocument();

    act(() => {
      navigateTo("settings", { section: "appearance" });
    });
    expect(screen.getByTestId("page-settings")).toBeInTheDocument();

    act(() => {
      navigateTo("projects");
    });
    expect(screen.getByTestId("page-projects")).toBeInTheDocument();
  });

  it("Ctrl+K 切换命令面板，触发器也可打开", () => {
    renderShell();
    expect(screen.queryByRole("dialog", { name: "palette" })).not.toBeInTheDocument();

    fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    expect(screen.getByRole("dialog", { name: "palette" })).toBeInTheDocument();

    fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    expect(screen.queryByRole("dialog", { name: "palette" })).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "open-palette" }));
    expect(screen.getByRole("dialog", { name: "palette" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "close-palette" }));
    expect(screen.queryByRole("dialog", { name: "palette" })).not.toBeInTheDocument();
  });
});
