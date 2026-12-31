import { act, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AppSettings } from "../types/domain";
import type { ThemeMode } from "../types/navigation";
import {
  THEME_CHANGED_EVENT,
  ThemeProvider,
  useTheme,
  type ThemeContextValue,
} from "./ThemeProvider";
import { THEME_STORAGE_KEY } from "./theme";

const mocks = vi.hoisted(() => ({
  emit: vi.fn(),
  listen: vi.fn(),
  getSettings: vi.fn(),
  updateSettings: vi.fn(),
  listeners: new Map<string, (event: { payload: unknown }) => void>(),
  desktop: true,
}));

vi.mock("@tauri-apps/api/event", () => ({
  emit: mocks.emit,
  listen: mocks.listen,
}));

vi.mock("../services/settings", () => ({
  getSettings: mocks.getSettings,
  updateSettings: mocks.updateSettings,
}));

vi.mock("../services/backend", () => ({
  isDesktopRuntime: () => mocks.desktop,
  toErrorMessage: (cause: unknown, fallback: string) => {
    if (
      cause &&
      typeof cause === "object" &&
      "message" in cause &&
      typeof (cause as { message: unknown }).message === "string"
    ) {
      return (cause as { message: string }).message;
    }
    return fallback;
  },
}));

const baseSettings: AppSettings = {
  defaultProjectFolder: null,
  theme: "system",
  showLastContextOnStartup: true,
  autoRestoreLastContext: false,
  language: null,
  autoUpdate: false,
};

const originalMatchMedia = window.matchMedia;
let mediaListeners: Array<(event: MediaQueryListEvent) => void> = [];
let mediaDark = false;

function installMatchMedia(initialDark: boolean): void {
  mediaDark = initialDark;
  mediaListeners = [];
  window.matchMedia = ((query: string) => ({
    get matches() {
      return mediaDark;
    },
    media: query,
    onchange: null,
    addEventListener: (_type: string, listener: (event: MediaQueryListEvent) => void) => {
      mediaListeners.push(listener);
    },
    removeEventListener: (_type: string, listener: (event: MediaQueryListEvent) => void) => {
      const index = mediaListeners.indexOf(listener);
      if (index >= 0) {
        mediaListeners.splice(index, 1);
      }
    },
    addListener: () => undefined,
    removeListener: () => undefined,
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
}

function setSystemDark(dark: boolean): void {
  mediaDark = dark;
  act(() => {
    for (const listener of [...mediaListeners]) {
      listener({ matches: dark } as MediaQueryListEvent);
    }
  });
}

let api: ThemeContextValue | null = null;

function Probe() {
  const theme = useTheme();
  api = theme;
  return (
    <div>
      <span data-testid="mode">{theme.mode}</span>
      <span data-testid="resolved">{theme.resolved}</span>
      <span data-testid="dark">{String(theme.isDark)}</span>
      <span data-testid="error">{theme.error ?? ""}</span>
    </div>
  );
}

function renderTheme() {
  return render(
    <ThemeProvider>
      <Probe />
    </ThemeProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  api = null;
  mocks.listeners.clear();
  mocks.desktop = true;
  mocks.getSettings.mockResolvedValue({ ...baseSettings });
  mocks.updateSettings.mockImplementation(async (next: AppSettings) => next);
  mocks.emit.mockResolvedValue(undefined);
  mocks.listen.mockImplementation(
    async (event: string, handler: (event: { payload: unknown }) => void) => {
      mocks.listeners.set(event, handler);
      return () => {
        mocks.listeners.delete(event);
      };
    },
  );
  window.localStorage.clear();
  delete document.documentElement.dataset.theme;
  delete document.documentElement.dataset.themeMode;
  installMatchMedia(false);
});

afterEach(() => {
  api = null;
  window.matchMedia = originalMatchMedia;
});

describe("ThemeProvider 主题单一实现", () => {
  it("挂载后从 SQLite 读取主题并写入 data-theme / data-theme-mode", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "aurora" });
    renderTheme();

    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("aurora"),
    );
    await waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe("aurora");
      expect(document.documentElement.dataset.themeMode).toBe("aurora");
    });
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("aurora");
    expect(screen.getByTestId("dark")).toHaveTextContent("true");
    expect(mocks.updateSettings).not.toHaveBeenCalled();
  });

  it("system 模式随系统明暗在 cloud / midnight 间切换，不写库不广播", async () => {
    renderTheme();
    await waitFor(() => expect(mocks.getSettings).toHaveBeenCalled());

    expect(screen.getByTestId("mode")).toHaveTextContent("system");
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(document.documentElement.dataset.themeMode).toBe("system");

    setSystemDark(true);
    expect(document.documentElement.dataset.theme).toBe("midnight");
    expect(document.documentElement.dataset.themeMode).toBe("system");
    expect(screen.getByTestId("resolved")).toHaveTextContent("midnight");

    setSystemDark(false);
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(document.documentElement.dataset.themeMode).toBe("system");
    expect(mocks.updateSettings).not.toHaveBeenCalled();
    expect(mocks.emit).not.toHaveBeenCalled();
  });

  it("setMode 写入完整设置、更新缓存并广播 theme-changed（规范 ID）", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "cloud" });
    renderTheme();
    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("cloud"),
    );

    await act(async () => {
      await api!.setMode("aurora");
    });

    expect(mocks.updateSettings).toHaveBeenCalledWith({
      ...baseSettings,
      theme: "aurora",
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("aurora");
    expect(document.documentElement.dataset.theme).toBe("aurora");
    expect(document.documentElement.dataset.themeMode).toBe("aurora");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("aurora");
    expect(mocks.emit).toHaveBeenCalledWith(THEME_CHANGED_EVENT, {
      theme: "aurora",
      source: "main",
    });
  });

  it("setMode 兼容旧值 light → cloud，保存规范 ID", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "midnight" });
    renderTheme();
    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("midnight"),
    );

    await act(async () => {
      await api!.setMode("light" as unknown as ThemeMode);
    });

    expect(mocks.updateSettings).toHaveBeenCalledWith({
      ...baseSettings,
      theme: "cloud",
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("cloud");
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("cloud");
    expect(mocks.emit).toHaveBeenCalledWith(THEME_CHANGED_EVENT, {
      theme: "cloud",
      source: "main",
    });
  });

  it("保存失败时回滚主题与本地缓存并给出错误，不广播", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "cloud" });
    mocks.updateSettings.mockRejectedValue({
      code: "DB_ERROR",
      message: "写入失败",
    });
    renderTheme();
    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("cloud"),
    );

    await act(async () => {
      await api!.setMode("oled");
    });

    expect(screen.getByTestId("mode")).toHaveTextContent("cloud");
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(document.documentElement.dataset.themeMode).toBe("cloud");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("cloud");
    expect(screen.getByTestId("error")).toHaveTextContent("写入失败");
    expect(mocks.emit).not.toHaveBeenCalled();
  });

  it("收到他窗 theme-changed 时应用主题但不写库、不回发；忽略自身来源", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "cloud" });
    renderTheme();
    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("cloud"),
    );
    await waitFor(() =>
      expect(mocks.listeners.has(THEME_CHANGED_EVENT)).toBe(true),
    );

    const handler = mocks.listeners.get(THEME_CHANGED_EVENT)!;
    act(() => {
      handler({ payload: { theme: "oled", source: "floating" } });
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("oled");
    expect(document.documentElement.dataset.theme).toBe("oled");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("oled");
    expect(mocks.updateSettings).not.toHaveBeenCalled();
    expect(mocks.emit).not.toHaveBeenCalled();

    // 自身来源（main）的广播应被忽略。
    act(() => {
      handler({ payload: { theme: "mint", source: "main" } });
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("oled");

    // 非法 payload 忽略。
    act(() => {
      handler({ payload: { theme: 123, source: "floating" } });
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("oled");
  });

  it("同源 storage 事件同步主题（不写库、不回发）", async () => {
    mocks.getSettings.mockResolvedValue({ ...baseSettings, theme: "cloud" });
    renderTheme();
    await waitFor(() =>
      expect(screen.getByTestId("mode")).toHaveTextContent("cloud"),
    );

    act(() => {
      window.dispatchEvent(
        new StorageEvent("storage", {
          key: THEME_STORAGE_KEY,
          newValue: "sunset",
        }),
      );
    });

    expect(screen.getByTestId("mode")).toHaveTextContent("sunset");
    expect(document.documentElement.dataset.theme).toBe("sunset");
    expect(document.documentElement.dataset.themeMode).toBe("sunset");
    expect(mocks.updateSettings).not.toHaveBeenCalled();
    expect(mocks.emit).not.toHaveBeenCalled();
  });

  it("非桌面环境不读写数据库、不注册 Tauri 事件", async () => {
    mocks.desktop = false;
    window.localStorage.setItem(THEME_STORAGE_KEY, "mint");
    renderTheme();

    expect(screen.getByTestId("mode")).toHaveTextContent("mint");
    expect(document.documentElement.dataset.theme).toBe("mint");
    expect(document.documentElement.dataset.themeMode).toBe("mint");
    await act(async () => {
      await api!.setMode("oled");
    });
    expect(screen.getByTestId("mode")).toHaveTextContent("oled");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("oled");
    expect(mocks.getSettings).not.toHaveBeenCalled();
    expect(mocks.updateSettings).not.toHaveBeenCalled();
    expect(mocks.listen).not.toHaveBeenCalled();
    expect(mocks.emit).not.toHaveBeenCalled();
  });
});
