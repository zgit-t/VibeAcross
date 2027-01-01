import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AppProvider } from "../context/AppContext";
import { RevisionProvider } from "../context/RevisionContext";
import { THEME_STORAGE_KEY } from "../context/theme";
import { ThemeProvider } from "../context/ThemeProvider";
import { ToolsProvider } from "../context/ToolsContext";
import { I18nProvider } from "../i18n";
import { SettingsPage } from "./SettingsPage";

// 设置页的备份 / 诊断 / 更新分区与主题系统无关，替换为空以免引入额外依赖。
vi.mock("../features/backup/BackupSection", () => ({
  BackupSection: () => null,
}));
vi.mock("../features/diagnostics/DiagnosticsSection", () => ({
  DiagnosticsSection: () => null,
}));
vi.mock("../features/update/UpdateSettingsSection", () => ({
  UpdateSettingsSection: () => null,
}));

function renderSettings() {
  return render(
    <ThemeProvider>
      <AppProvider>
        <I18nProvider>
          <RevisionProvider>
            <ToolsProvider>
              <SettingsPage />
            </ToolsProvider>
          </RevisionProvider>
        </I18nProvider>
      </AppProvider>
    </ThemeProvider>,
  );
}

beforeEach(() => {
  window.localStorage.clear();
  delete document.documentElement.dataset.theme;
  delete document.documentElement.dataset.themeMode;
});

describe("SettingsPage 主题设置（D1.8 / N3）", () => {
  it("主题分段控件提供 7 个规范选项", () => {
    renderSettings();
    const group = screen.getByRole("group", { name: "主题" });
    const labels = within(group)
      .getAllByRole("button")
      .map((button) => button.textContent?.trim());
    expect(labels).toEqual([
      "午夜",
      "云白",
      "极光",
      "薄荷",
      "日落",
      "纯黑",
      "跟随系统",
    ]);
  });

  it("切换主题即时应用到 <html> 并写入本地缓存（非桌面环境不写库）", () => {
    renderSettings();
    fireEvent.click(screen.getByRole("button", { name: "极光" }));
    expect(document.documentElement.dataset.theme).toBe("aurora");
    expect(document.documentElement.dataset.themeMode).toBe("aurora");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("aurora");

    fireEvent.click(screen.getByRole("button", { name: "跟随系统" }));
    expect(document.documentElement.dataset.themeMode).toBe("system");
    // jsdom 的 matchMedia 默认 matches=false → 浅色解析为 cloud。
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("system");
  });
});
