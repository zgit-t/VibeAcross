import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BUILTIN_TOOL_IDS } from "../config/tools";
import type { ToolEntry, ToolState } from "../types/domain";
import { RevisionProvider } from "./RevisionContext";
import { DETECT_CONCURRENCY, ToolsProvider, useTools } from "./ToolsContext";

const mocks = vi.hoisted(() => ({
  listTools: vi.fn(),
  detectTools: vi.fn(),
  addTool: vi.fn(),
}));

vi.mock("../services/tools", () => ({
  listTools: mocks.listTools,
  detectTools: mocks.detectTools,
  addTool: mocks.addTool,
  revalidateTool: vi.fn(),
  updateTool: vi.fn(),
  removeTool: vi.fn(),
  setDefaultTool: vi.fn(),
  resolveToolCommand: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn().mockResolvedValue(() => undefined),
}));

function entry(overrides: Partial<ToolEntry> = {}): ToolEntry {
  return {
    id: "t1",
    toolId: "trae",
    name: "Trae CN",
    vendor: "ByteDance",
    description: "AI IDE",
    toolType: "cli",
    source: "auto",
    status: "detected",
    executablePath: null,
    commandName: "trae",
    version: "1.0.0",
    detectionMethod: "自动扫描",
    isCustom: false,
    isDefault: false,
    detectedAt: "2026-01-01T00:00:00Z",
    lastError: null,
    createdAt: null,
    updatedAt: null,
    autoDetectReliable: true,
    detectionNote: "",
    launch: { support: "supported", method: "folderArgument", reason: "" },
    restore: {
      level: "project",
      levelReason: "",
      session: "unsupported",
      sessionReason: "",
    },
    installed: true,
    ...overrides,
  };
}

function stateWith(entries: ToolEntry[]): ToolState {
  return { entries, lastDetectionAt: "2026-01-01T00:00:00Z" };
}

function Probe() {
  const tools = useTools();
  return (
    <div>
      <span data-testid="count">{tools.tools.length}</span>
      <span data-testid="names">
        {tools.tools.map((tool) => tool.name).join(",")}
      </span>
      <span data-testid="detecting">{String(tools.detecting)}</span>
      <span data-testid="error">{tools.error ?? ""}</span>
      <button
        type="button"
        onClick={() => {
          void tools.detect().catch(() => undefined);
        }}
      >
        全部检测
      </button>
      <button
        type="button"
        onClick={() => {
          void tools.detect("trae").catch(() => undefined);
        }}
      >
        检测单工具
      </button>
    </div>
  );
}

function renderTools() {
  return render(
    <RevisionProvider>
      <ToolsProvider>
        <Probe />
      </ToolsProvider>
    </RevisionProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
  };
});

afterEach(() => {
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});

describe("ToolsContext 检测编排", () => {
  it("全量检测按内置工具逐个调用，并发不超过 2，最终状态以 list_tools 为准", async () => {
    let active = 0;
    let maxActive = 0;
    mocks.listTools
      .mockResolvedValueOnce(stateWith([]))
      .mockResolvedValueOnce(stateWith([entry()]));
    mocks.detectTools.mockImplementation(async () => {
      active += 1;
      maxActive = Math.max(maxActive, active);
      await new Promise((resolve) => setTimeout(resolve, 3));
      active -= 1;
      return stateWith([]);
    });

    renderTools();
    await waitFor(() => expect(mocks.listTools).toHaveBeenCalledTimes(1));

    fireEvent.click(screen.getByRole("button", { name: "全部检测" }));

    await waitFor(() =>
      expect(screen.getByTestId("count")).toHaveTextContent("1"),
    );
    expect(mocks.detectTools).toHaveBeenCalledTimes(BUILTIN_TOOL_IDS.length);
    expect(mocks.detectTools.mock.calls.map(([id]) => id).sort()).toEqual(
      [...BUILTIN_TOOL_IDS].sort(),
    );
    expect(maxActive).toBeLessThanOrEqual(DETECT_CONCURRENCY);
    expect(maxActive).toBe(DETECT_CONCURRENCY);
    expect(mocks.listTools).toHaveBeenCalledTimes(2);
    expect(screen.getByTestId("detecting")).toHaveTextContent("false");
    expect(screen.getByTestId("error")).toHaveTextContent("");
  });

  it("单工具检测只调用一次 detect_tools(toolId) 并用返回值更新", async () => {
    mocks.listTools.mockResolvedValue(stateWith([]));
    mocks.detectTools.mockResolvedValue(stateWith([entry({ name: "Trae 新版" })]));

    renderTools();
    await waitFor(() => expect(mocks.listTools).toHaveBeenCalledTimes(1));

    fireEvent.click(screen.getByRole("button", { name: "检测单工具" }));
    await waitFor(() =>
      expect(screen.getByTestId("names")).toHaveTextContent("Trae 新版"),
    );
    expect(mocks.detectTools).toHaveBeenCalledTimes(1);
    expect(mocks.detectTools).toHaveBeenCalledWith("trae");
    expect(mocks.listTools).toHaveBeenCalledTimes(1);
  });

  it("部分工具检测失败：仍应用最终状态并保留失败提示", async () => {
    mocks.listTools
      .mockResolvedValueOnce(stateWith([]))
      .mockResolvedValueOnce(stateWith([entry()]));
    mocks.detectTools.mockImplementation(async (toolId: string) => {
      if (toolId === "trae") {
        throw new Error("检测超时");
      }
      return stateWith([]);
    });

    renderTools();
    await waitFor(() => expect(mocks.listTools).toHaveBeenCalledTimes(1));

    fireEvent.click(screen.getByRole("button", { name: "全部检测" }));
    await waitFor(() =>
      expect(screen.getByTestId("error")).toHaveTextContent("检测超时"),
    );
    expect(screen.getByTestId("count")).toHaveTextContent("1");
    expect(mocks.listTools).toHaveBeenCalledTimes(2);
  });

  it("全部工具都失败：不读取最终状态，展示错误并保留原状态", async () => {
    mocks.listTools.mockResolvedValueOnce(stateWith([entry({ name: "既有工具" })]));
    mocks.detectTools.mockRejectedValue(new Error("检测不可用"));

    renderTools();
    await waitFor(() =>
      expect(screen.getByTestId("names")).toHaveTextContent("既有工具"),
    );

    fireEvent.click(screen.getByRole("button", { name: "全部检测" }));
    await waitFor(() =>
      expect(screen.getByTestId("error")).toHaveTextContent("检测不可用"),
    );
    expect(screen.getByTestId("names")).toHaveTextContent("既有工具");
    expect(mocks.listTools).toHaveBeenCalledTimes(1);
    expect(screen.getByTestId("detecting")).toHaveTextContent("false");
  });
});
