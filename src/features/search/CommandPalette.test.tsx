import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { I18nProvider } from "../../i18n";
import {
  PageActionProvider,
  useRegisterPageCommands,
} from "../../context/PageActionContext";
import type { PageCommand } from "../../context/PageActionContext";
import { CommandPalette } from "./CommandPalette";

const mocks = vi.hoisted(() => ({
  navigate: vi.fn(),
  openProject: vi.fn(),
  openTask: vi.fn(),
  openSession: vi.fn(),
  openTutorial: vi.fn(),
  setMode: vi.fn(),
  setLanguage: vi.fn(),
  desktop: false,
  globalSearch: vi.fn(),
  listTools: vi.fn(),
}));

vi.mock("../../context/AppContext", () => ({
  useApp: () => ({
    navigate: mocks.navigate,
    openProject: mocks.openProject,
    openTask: mocks.openTask,
    openSession: mocks.openSession,
    openTutorial: mocks.openTutorial,
    language: "zh-CN",
    setLanguage: mocks.setLanguage,
  }),
}));

vi.mock("../../context/ThemeProvider", () => ({
  useTheme: () => ({ mode: "midnight", setMode: mocks.setMode }),
}));

vi.mock("../../services/backend", () => ({
  isDesktopRuntime: () => mocks.desktop,
  toErrorMessage: (cause: unknown, fallback: string) =>
    cause instanceof Error ? cause.message : fallback,
}));

vi.mock("../../services/search", () => ({
  globalSearch: mocks.globalSearch,
}));

vi.mock("../../services/tools", () => ({
  listTools: mocks.listTools,
}));

const runCommand = vi.fn();
const PAGE_COMMANDS: PageCommand[] = [
  {
    id: "add-project",
    label: "添加项目",
    hint: "新建或导入项目",
    run: runCommand,
  },
];

function PageCommands() {
  useRegisterPageCommands(PAGE_COMMANDS);
  return null;
}

function renderPalette(options: { pageCommands?: boolean } = {}) {
  const onClose = vi.fn();
  render(
    <I18nProvider>
      <PageActionProvider>
        <CommandPalette open onClose={onClose} />
        {options.pageCommands ? <PageCommands /> : null}
      </PageActionProvider>
    </I18nProvider>,
  );
  return { onClose };
}

beforeEach(() => {
  vi.clearAllMocks();
  mocks.desktop = false;
});

describe("CommandPalette", () => {
  it("打开时聚焦输入框，空查询展示导航与主题，Esc 关闭", () => {
    const { onClose } = renderPalette();
    const input = screen.getByRole("combobox", {
      name: "搜索页面、对象或运行命令…",
    });
    expect(input).toHaveFocus();
    expect(screen.getByRole("group", { name: "导航" })).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "主题" })).toBeInTheDocument();
    expect(screen.getAllByRole("option")).toHaveLength(14);

    fireEvent.keyDown(document, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("方向键移动高亮，Enter 执行导航", () => {
    const { onClose } = renderPalette();
    const input = screen.getByRole("combobox");
    fireEvent.keyDown(input, { key: "ArrowDown" });
    const projectOption = screen.getByRole("option", { name: "项目" });
    expect(projectOption).toHaveAttribute("aria-selected", "true");

    fireEvent.keyDown(input, { key: "Enter" });
    expect(mocks.navigate).toHaveBeenCalledWith("projects");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("选择主题调用 useTheme.setMode", () => {
    const { onClose } = renderPalette();
    fireEvent.click(screen.getByRole("option", { name: "纯黑" }));
    expect(mocks.setMode).toHaveBeenCalledWith("oled");
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("显示并执行当前页面注册的动作", () => {
    const { onClose } = renderPalette({ pageCommands: true });
    expect(screen.getByRole("group", { name: "页面动作" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("option", { name: /添加项目/ }));
    expect(runCommand).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("输入关键词时过滤命令并搜索本地教程（非桌面模式不调用后端）", () => {
    renderPalette();
    const input = screen.getByRole("combobox");
    fireEvent.change(input, { target: { value: "Claude" } });

    const tutorialGroup = screen.getByRole("group", { name: "教程" });
    expect(tutorialGroup).toBeInTheDocument();
    expect(
      screen.getByText("对象搜索仅在桌面应用中可用。"),
    ).toBeInTheDocument();
    expect(mocks.globalSearch).not.toHaveBeenCalled();

    fireEvent.click(within(tutorialGroup).getAllByRole("option")[0]);
    expect(mocks.openTutorial).toHaveBeenCalledWith(
      "claude-code",
      expect.any(String),
      expect.any(String),
    );
  });

  it("桌面模式下防抖搜索项目 / 任务 / 上下文 / 工具并跳转", async () => {
    mocks.desktop = true;
    mocks.globalSearch.mockResolvedValue({
      query: "claude",
      projects: [{ id: "p1", name: "项目 A", path: "D:\\A" }],
      tasks: [
        {
          task: { id: "t1", title: "任务 A" },
          projectName: "项目 A",
        },
      ],
      sessions: [
        {
          id: "c1",
          label: "上下文 A",
          projectName: "项目 A",
          toolName: "Claude Code",
          taskTitle: null,
        },
      ],
    });
    mocks.listTools.mockResolvedValue({
      entries: [
        {
          id: "e1",
          toolId: "claude-code",
          name: "Claude Code",
          vendor: "Anthropic",
          executablePath: "C:\\claude.exe",
          commandName: "claude",
        },
      ],
      lastDetectionAt: null,
    });

    const { onClose } = renderPalette();
    fireEvent.change(screen.getByRole("combobox"), {
      target: { value: "claude" },
    });

    await waitFor(
      () => {
        expect(
          within(screen.getByRole("group", { name: "项目" })).getByRole(
            "option",
            { name: /项目 A/ },
          ),
        ).toBeInTheDocument();
      },
      { timeout: 1500 },
    );
    expect(mocks.globalSearch).toHaveBeenCalledWith("claude", 5);
    expect(mocks.listTools).toHaveBeenCalled();
    expect(screen.getByRole("group", { name: "任务" })).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "工作上下文" })).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "工具" })).toBeInTheDocument();

    fireEvent.click(
      within(screen.getByRole("group", { name: "项目" })).getByRole("option", {
        name: /项目 A/,
      }),
    );
    expect(mocks.openProject).toHaveBeenCalledWith("p1");

    fireEvent.click(
      within(screen.getByRole("group", { name: "工具" })).getByRole("option", {
        name: /Claude Code/,
      }),
    );
    expect(mocks.navigate).toHaveBeenCalledWith("tools", {
      toolId: "claude-code",
    });
    expect(onClose).toHaveBeenCalled();
  });
});
