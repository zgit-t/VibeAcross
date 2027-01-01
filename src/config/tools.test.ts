import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { BUILTIN_TOOL_IDS } from "./tools";

describe("config/tools 内置工具清单", () => {
  it("与 Rust 目录 src-tauri/src/tools/catalog.rs 的工具 id 及顺序一致", () => {
    const catalog = readFileSync("src-tauri/src/tools/catalog.rs", "utf8");
    const ids = Array.from(
      catalog.matchAll(/\bid:\s*"([a-z0-9-]+)"/g),
      (match) => match[1],
    );
    expect(ids.length).toBeGreaterThan(0);
    expect([...BUILTIN_TOOL_IDS]).toEqual(ids);
  });
});
