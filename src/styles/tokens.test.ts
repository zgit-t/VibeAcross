import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const tokensCss = readFileSync("src/styles/tokens.css", "utf8");

/**
 * 冻结校验（D1.8 §1.2 / G1 最终复核 2026-12-31）：
 * tokens.css 中 6 套显式主题 × 37 个语义令牌必须与冻结色板完全一致。
 * 任何改色都必须先走设计变更审查并同步更新本测试与 D1.8、主题预览。
 */
const THEMES = ["midnight", "cloud", "aurora", "mint", "sunset", "oled"] as const;
type ThemeId = (typeof THEMES)[number];

/** [D1.8 令牌名, [midnight, cloud, aurora, mint, sunset, oled]] */
const FROZEN: Array<[string, [string, string, string, string, string, string]]> = [
  ["bg", ["#0B1017", "#F3F5F9", "#0E0B1C", "#F1F8F4", "#FAF5EE", "#000000"]],
  ["bg-subtle", ["#0E141D", "#EAEEF5", "#120F24", "#E6F2EC", "#F3EBE0", "#050505"]],
  ["surface", ["#131B26", "#FFFFFF", "#181430", "#FFFFFF", "#FFFDF9", "#0A0A0A"]],
  ["surface-raised", ["#1A2432", "#FFFFFF", "#211B40", "#FFFFFF", "#FFFFFF", "#121212"]],
  ["surface-sunken", ["#0D131C", "#F1F4F9", "#100D20", "#EEF6F1", "#F6EFE6", "#000000"]],
  ["surface-hover", ["#1B2635", "#EEF2F8", "#221C42", "#E9F4EE", "#F5EDE3", "#161616"]],
  ["surface-active", ["#223043", "#E2E9F4", "#2C2452", "#DCEBE3", "#ECE1D3", "#202020"]],
  ["border", ["#243041", "#DDE3EC", "#302850", "#D4E3DB", "#E6D9C8", "#242424"]],
  ["border-strong", ["#5E718C", "#7B8AA0", "#7565A4", "#6E8C7F", "#97826B", "#6A6A6A"]],
  ["text", ["#E8EEF7", "#111827", "#ECE8FA", "#10231C", "#271A10", "#F2F2F2"]],
  ["text-secondary", ["#A9B7CA", "#4B5768", "#B5ACD6", "#445C51", "#5C4A3A", "#B3B3B3"]],
  ["text-tertiary", ["#7C8CA3", "#6B7789", "#8A80AE", "#647C71", "#7D6A58", "#858585"]],
  ["text-disabled", ["#5A6A80", "#9AA5B4", "#655C87", "#93A79D", "#A3937F", "#5C5C5C"]],
  ["accent", ["#5B9DFF", "#2457E6", "#A78BFA", "#0E7A5F", "#B2461F", "#4D9BFF"]],
  ["accent-hover", ["#79B0FF", "#1C49C6", "#BBA3FF", "#0A6550", "#9A3A17", "#70AEFF"]],
  ["accent-active", ["#4A88E8", "#163CA6", "#8E70EE", "#085240", "#833012", "#3A85EC"]],
  ["accent-contrast", ["#0A1424", "#FFFFFF", "#150F2B", "#FFFFFF", "#FFFFFF", "#04101F"]],
  [
    "accent-soft",
    [
      "rgba(91,157,255,.16)",
      "#E7EDFD",
      "rgba(167,139,250,.16)",
      "#DFF2EA",
      "#F8E4DA",
      "rgba(77,155,255,.14)",
    ],
  ],
  [
    "accent-border",
    [
      "rgba(91,157,255,.45)",
      "#AEC2FA",
      "rgba(167,139,250,.45)",
      "#9FD4C2",
      "#E3B49B",
      "rgba(77,155,255,.42)",
    ],
  ],
  ["focus-ring", ["#7FB3FF", "#2457E6", "#C2ACFF", "#0E7A5F", "#B2461F", "#70AEFF"]],
  ["success", ["#4CC38A", "#18794E", "#5FD3A4", "#157A4F", "#2F7A4F", "#3FD08E"]],
  [
    "success-soft",
    [
      "rgba(76,195,138,.15)",
      "#E3F4EB",
      "rgba(95,211,164,.15)",
      "#DDF2E7",
      "#E4F2E9",
      "rgba(63,208,142,.14)",
    ],
  ],
  ["warning", ["#E6B450", "#9A6200", "#EFBF6A", "#8A5A00", "#8A5C00", "#E8B84E"]],
  [
    "warning-soft",
    [
      "rgba(230,180,80,.15)",
      "#FBF0DA",
      "rgba(239,191,106,.15)",
      "#F7EDD8",
      "#F8ECD6",
      "rgba(232,184,78,.14)",
    ],
  ],
  ["danger", ["#F2707C", "#C0362C", "#FF7D93", "#B83A32", "#B23A2E", "#FF6B7A"]],
  [
    "danger-soft",
    [
      "rgba(242,112,124,.15)",
      "#FBE8E6",
      "rgba(255,125,147,.15)",
      "#F8E4E2",
      "#F8E3E0",
      "rgba(255,107,122,.14)",
    ],
  ],
  ["info", ["#6AB8F7", "#1D64C2", "#7DC8FF", "#1B6AA8", "#2B66A6", "#5FB6FF"]],
  [
    "info-soft",
    [
      "rgba(106,184,247,.15)",
      "#E5EFFC",
      "rgba(125,200,255,.15)",
      "#E1EEF9",
      "#E6EFF9",
      "rgba(95,182,255,.14)",
    ],
  ],
  [
    "overlay",
    [
      "rgba(4,8,14,.66)",
      "rgba(15,23,42,.42)",
      "rgba(6,4,14,.68)",
      "rgba(9,28,20,.42)",
      "rgba(38,22,10,.40)",
      "rgba(0,0,0,.80)",
    ],
  ],
  [
    "shadow-1",
    [
      "0 1px 2px rgba(0,0,0,.35)",
      "0 1px 2px rgba(16,24,40,.08)",
      "0 1px 2px rgba(0,0,0,.38)",
      "0 1px 2px rgba(10,40,29,.08)",
      "0 1px 2px rgba(60,36,18,.10)",
      "none",
    ],
  ],
  [
    "shadow-2",
    [
      "0 16px 40px rgba(0,0,0,.50)",
      "0 16px 40px rgba(16,24,40,.16)",
      "0 16px 40px rgba(0,0,0,.52)",
      "0 16px 40px rgba(10,40,29,.16)",
      "0 16px 40px rgba(60,36,18,.18)",
      "none",
    ],
  ],
  ["chart-1", ["#5B9DFF", "#2457E6", "#A78BFA", "#0E7A5F", "#B2461F", "#4D9BFF"]],
  ["chart-2", ["#4CC38A", "#0E8F6E", "#5FD3A4", "#2C6FD1", "#2F7A4F", "#3FD08E"]],
  ["chart-3", ["#E6B450", "#C97A12", "#EFBF6A", "#C08A16", "#2B66A6", "#E8B84E"]],
  ["chart-4", ["#C08CFF", "#7B4DFF", "#64D2E8", "#8A5AD6", "#A05EBE", "#B98CFF"]],
  ["chart-5", ["#6AD5E8", "#0E9AAB", "#FF8FA8", "#1E9CA8", "#C08A16", "#57D3E0"]],
  ["chart-6", ["#F27C9B", "#D24A7A", "#7EA6FF", "#CC5677", "#1E8F8A", "#FF7A9C"]],
];

/** 令牌名 → CSS 变量名（`focus-ring` 颜色以 `--focus-ring-color` 实现，避免与旧圆环阴影变量冲突）。 */
const VAR_NAME: Record<string, string> = { "focus-ring": "--focus-ring-color" };

const COLOR_SCHEME: Record<ThemeId, "dark" | "light"> = {
  midnight: "dark",
  cloud: "light",
  aurora: "dark",
  mint: "light",
  sunset: "light",
  oled: "dark",
};

function normalize(value: string): string {
  return value
    .replace(/\s+/g, "")
    // 规范化小数写法（.16 / 0.16 / .160 视为同一数值）。
    .replace(/\d*\.\d+/g, (num) => String(Number(num)))
    .toLowerCase();
}

function themeBlock(theme: ThemeId): string {
  const selector =
    theme === "midnight"
      ? /:root\s*,\s*:root\[data-theme="midnight"\]\s*\{([^}]*)\}/
      : new RegExp(`:root\\[data-theme="${theme}"\\]\\s*\\{([^}]*)\\}`);
  const block = tokensCss.match(selector);
  if (!block) {
    throw new Error(`tokens.css 缺少主题块：${theme}`);
  }
  return block[1];
}

function parseVars(body: string): Record<string, string> {
  const vars: Record<string, string> = {};
  for (const match of body.matchAll(/--([a-z0-9-]+)\s*:\s*([^;]+);/g)) {
    vars[`--${match[1]}`] = normalize(match[2]);
  }
  return vars;
}

describe("tokens.css 冻结色板（D1.8 §1.2）", () => {
  it("包含 6 个显式主题 × 37 个语义令牌", () => {
    expect(FROZEN).toHaveLength(37);
    for (const theme of THEMES) {
      const vars = parseVars(themeBlock(theme));
      for (const [token] of FROZEN) {
        const varName = VAR_NAME[token] ?? `--${token}`;
        expect(
          vars[varName],
          `${theme} 缺少令牌 ${token}（${varName}）`,
        ).toBeDefined();
      }
    }
  });

  it.each(THEMES)("%s 主题的 37 个令牌与冻结值完全一致", (theme) => {
    const index = THEMES.indexOf(theme);
    const vars = parseVars(themeBlock(theme));
    for (const [token, values] of FROZEN) {
      const varName = VAR_NAME[token] ?? `--${token}`;
      expect(
        vars[varName],
        `${theme} / ${token}（${varName}）`,
      ).toBe(normalize(values[index]));
    }
  });

  it.each(THEMES)("%s 主题的 color-scheme 正确", (theme) => {
    const body = themeBlock(theme);
    expect(body).toMatch(
      new RegExp(`color-scheme:\\s*${COLOR_SCHEME[theme]}`),
    );
  });

  it("只使用 6 个显式 data-theme 值（不含旧 light/dark 选择器）", () => {
    expect(tokensCss).not.toContain('data-theme="light"');
    expect(tokensCss).not.toContain('data-theme="dark"');
  });

  it("旧组件兼容别名映射到冻结语义令牌", () => {
    expect(tokensCss).toContain("--color-panel: var(--surface);");
    expect(tokensCss).toContain("--color-text: var(--text);");
    expect(tokensCss).toContain("--color-border: var(--border);");
    expect(tokensCss).toContain("--color-text-muted: var(--text-secondary);");
    expect(tokensCss).toContain("--shadow-sm: var(--shadow-1);");
    expect(tokensCss).toContain(
      "--focus-ring: 0 0 0 2px var(--bg), 0 0 0 4px var(--focus-ring-color);",
    );
  });

  it("外壳布局令牌为冻结尺寸（Rail 200 / 折叠 56、命令栏 52）", () => {
    expect(tokensCss).toContain("--sidebar-width: 200px;");
    expect(tokensCss).toContain("--sidebar-width-collapsed: 56px;");
    expect(tokensCss).toContain("--topbar-height: 52px;");
  });

  it("prefers-reduced-motion 下关闭过渡时长", () => {
    expect(tokensCss).toMatch(
      /@media \(prefers-reduced-motion: reduce\)[\s\S]*--transition-theme:\s*0ms/,
    );
  });
});

/**
 * 基础组件样式约束（D1.8 §1 / Stage 3 工作项 2）：
 * 不硬编码颜色、不使用旧兼容别名，所有颜色均来自冻结语义令牌。
 */
const uiCssFiles = readdirSync("src/components/ui").filter((file) =>
  file.endsWith(".css"),
);

describe("组件样式令牌约束", () => {
  it("存在待校验的组件样式文件", () => {
    expect(uiCssFiles.length).toBeGreaterThan(0);
  });

  it.each(uiCssFiles)("%s 仅引用语义令牌（无硬编码颜色 / 旧别名）", (file) => {
    const css = readFileSync(`src/components/ui/${file}`, "utf8");
    expect(css, `${file} 未引用任何令牌变量`).toMatch(/var\(--/);
    expect(css, `${file} 存在十六进制颜色`).not.toMatch(
      /#[0-9a-fA-F]{3,8}\b/,
    );
    expect(css, `${file} 存在 rgb/hsl 颜色函数`).not.toMatch(
      /\b(?:rgba?|hsla?)\(/,
    );
    expect(css, `${file} 使用了旧 --color-* 兼容别名`).not.toMatch(
      /--color-[a-z0-9-]+/,
    );
  });
});
