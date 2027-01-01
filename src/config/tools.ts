/**
 * 内置工具定义 id（与 `src-tauri/src/tools/catalog.rs` 的 CATALOG 顺序一致）。
 *
 * 全量检测需要按工具逐个并发调用 `detect_tools(toolId)`（上限 2），因此前端
 * 保留这份稳定清单；`src/config/tools.test.ts` 读取 catalog.rs 校验两者一致。
 */
export const BUILTIN_TOOL_IDS: readonly string[] = [
  "trae",
  "trae-solo",
  "workbuddy",
  "claude-code",
  "codex-cli",
  "cursor",
  "opencode",
  "opencode-desktop",
];
