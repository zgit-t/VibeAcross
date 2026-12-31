import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  EXPLICIT_THEME_MODES,
  THEME_MODES,
  THEME_STORAGE_KEY,
  applyInitialTheme,
  applyTheme,
  getSystemTheme,
  isDarkTheme,
  isThemeMode,
  normalizeThemeMode,
  persistThemeMode,
  readStoredThemeMode,
  resolveTheme,
} from "./theme";

const originalMatchMedia = window.matchMedia;

function installMatchMedia(dark: boolean): void {
  window.matchMedia = ((query: string) => ({
    matches: dark,
    media: query,
    onchange: null,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
    addListener: () => undefined,
    removeListener: () => undefined,
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
}

beforeEach(() => {
  window.localStorage.clear();
  window.matchMedia = originalMatchMedia;
  delete document.documentElement.dataset.theme;
  delete document.documentElement.dataset.themeMode;
});

afterEach(() => {
  window.matchMedia = originalMatchMedia;
});

describe("主题常量与 7 值判断", () => {
  it("6 套显式色板 + system 共 7 个规范值", () => {
    expect(THEME_MODES).toEqual([
      "midnight",
      "cloud",
      "aurora",
      "mint",
      "sunset",
      "oled",
      "system",
    ]);
    expect(EXPLICIT_THEME_MODES).toHaveLength(6);
    expect(THEME_MODES).toHaveLength(7);
  });

  it("isThemeMode 只接受规范 7 值", () => {
    for (const mode of THEME_MODES) {
      expect(isThemeMode(mode)).toBe(true);
    }
    expect(isThemeMode("light")).toBe(false);
    expect(isThemeMode("dark")).toBe(false);
    expect(isThemeMode("MIDNIGHT")).toBe(false);
    expect(isThemeMode(null)).toBe(false);
  });
});

describe("normalizeThemeMode（兼容映射与非法回落）", () => {
  it("规范值原样保留，空白与大小写规范化", () => {
    expect(normalizeThemeMode("midnight")).toBe("midnight");
    expect(normalizeThemeMode("cloud")).toBe("cloud");
    expect(normalizeThemeMode("aurora")).toBe("aurora");
    expect(normalizeThemeMode("mint")).toBe("mint");
    expect(normalizeThemeMode("sunset")).toBe("sunset");
    expect(normalizeThemeMode("oled")).toBe("oled");
    expect(normalizeThemeMode("system")).toBe("system");
    expect(normalizeThemeMode(" MIDNIGHT ")).toBe("midnight");
    expect(normalizeThemeMode("Cloud")).toBe("cloud");
    expect(normalizeThemeMode("  solarized ")).toBe("system");
  });

  it("旧值 light → cloud、dark → midnight", () => {
    expect(normalizeThemeMode("light")).toBe("cloud");
    expect(normalizeThemeMode("LIGHT")).toBe("cloud");
    expect(normalizeThemeMode(" light ")).toBe("cloud");
    expect(normalizeThemeMode("dark")).toBe("midnight");
    expect(normalizeThemeMode(" Dark ")).toBe("midnight");
  });

  it("缺失 / 空白 / 非法值回退 system", () => {
    expect(normalizeThemeMode(null)).toBe("system");
    expect(normalizeThemeMode(undefined)).toBe("system");
    expect(normalizeThemeMode("")).toBe("system");
    expect(normalizeThemeMode("   ")).toBe("system");
    expect(normalizeThemeMode("neon")).toBe("system");
  });
});

describe("resolveTheme（system 解析）", () => {
  it("显式模式直接返回自身，不受系统明暗影响", () => {
    expect(resolveTheme("midnight", "light")).toBe("midnight");
    expect(resolveTheme("cloud", "dark")).toBe("cloud");
    expect(resolveTheme("aurora", "light")).toBe("aurora");
    expect(resolveTheme("mint", "dark")).toBe("mint");
    expect(resolveTheme("sunset", "dark")).toBe("sunset");
    expect(resolveTheme("oled", "light")).toBe("oled");
  });

  it("system：深色 → midnight，浅色 → cloud", () => {
    expect(resolveTheme("system", "dark")).toBe("midnight");
    expect(resolveTheme("system", "light")).toBe("cloud");
  });

  it("getSystemTheme 读取 prefers-color-scheme", () => {
    installMatchMedia(true);
    expect(getSystemTheme()).toBe("dark");
    installMatchMedia(false);
    expect(getSystemTheme()).toBe("light");
  });
});

describe("applyTheme / isDarkTheme", () => {
  it("同时写 data-theme（6 色板）与 data-theme-mode（7 模式）", () => {
    applyTheme("cloud", "system");
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(document.documentElement.dataset.themeMode).toBe("system");

    applyTheme("midnight", "midnight");
    expect(document.documentElement.dataset.theme).toBe("midnight");
    expect(document.documentElement.dataset.themeMode).toBe("midnight");
  });

  it("深色色板为 midnight / aurora / oled", () => {
    expect(isDarkTheme("midnight")).toBe(true);
    expect(isDarkTheme("aurora")).toBe(true);
    expect(isDarkTheme("oled")).toBe(true);
    expect(isDarkTheme("cloud")).toBe(false);
    expect(isDarkTheme("mint")).toBe(false);
    expect(isDarkTheme("sunset")).toBe(false);
  });
});

describe("本地缓存读写与首帧应用", () => {
  it("读取缓存时按规则归一化", () => {
    window.localStorage.setItem(THEME_STORAGE_KEY, "dark");
    expect(readStoredThemeMode()).toBe("midnight");
    window.localStorage.setItem(THEME_STORAGE_KEY, "light");
    expect(readStoredThemeMode()).toBe("cloud");
    window.localStorage.setItem(THEME_STORAGE_KEY, "aurora");
    expect(readStoredThemeMode()).toBe("aurora");
    window.localStorage.setItem(THEME_STORAGE_KEY, "solarized");
    expect(readStoredThemeMode()).toBe("system");
  });

  it("持久化只写规范 ID（旧值先规范化）", () => {
    persistThemeMode("light" as unknown as never);
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("cloud");
    persistThemeMode("oled");
    expect(window.localStorage.getItem(THEME_STORAGE_KEY)).toBe("oled");
  });

  it("applyInitialTheme 在挂载前同步应用主题", () => {
    installMatchMedia(false);
    window.localStorage.setItem(THEME_STORAGE_KEY, "dark");
    applyInitialTheme();
    expect(document.documentElement.dataset.theme).toBe("midnight");
    expect(document.documentElement.dataset.themeMode).toBe("midnight");

    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.themeMode;
    window.localStorage.setItem(THEME_STORAGE_KEY, "system");
    applyInitialTheme();
    expect(document.documentElement.dataset.theme).toBe("cloud");
    expect(document.documentElement.dataset.themeMode).toBe("system");

    installMatchMedia(true);
    applyInitialTheme();
    expect(document.documentElement.dataset.theme).toBe("midnight");
    expect(document.documentElement.dataset.themeMode).toBe("system");
  });
});
