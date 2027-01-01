import { act, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { WorkspaceSession } from "../types/domain";
import { RevisionProvider } from "./RevisionContext";
import { WorkspaceProvider, compareWorkspaceSessions, useWorkspace } from "./WorkspaceContext";

const mocks = vi.hoisted(() => ({
  list: vi.fn(),
  update: vi.fn(),
  remove: vi.fn(),
  restore: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("../services/workspace", () => ({
  listWorkspaceSessions: mocks.list,
  lastWorkspaceSession: vi.fn(),
  createWorkspaceSession: vi.fn(),
  updateWorkspaceSession: mocks.update,
  deleteWorkspaceSession: mocks.remove,
  restoreWorkspaceSession: mocks.restore,
}));

vi.mock("./AppContext", () => ({
  useApp: () => ({ settingsLoaded: true, autoRestoreLastContext: false }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: mocks.listen,
}));

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();

function session(overrides: Partial<WorkspaceSession> = {}): WorkspaceSession {
  return {
    id: "w1",
    projectId: "p1",
    projectName: "项目 A",
    projectPathExists: true,
    toolId: null,
    toolName: null,
    taskId: null,
    taskTitle: null,
    label: "上下文 1",
    restoreLevel: "project",
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-02T00:00:00Z",
    lastUsedAt: null,
    lastRestoreStatus: null,
    lastRestoreError: null,
    ...overrides,
  };
}

let api: ReturnType<typeof useWorkspace> | null = null;

function Probe() {
  api = useWorkspace();
  return (
    <ul>
      {api.sessions.map((item) => (
        <li key={item.id}>{item.label ?? item.id}</li>
      ))}
    </ul>
  );
}

function renderWorkspace() {
  return render(
    <RevisionProvider>
      <WorkspaceProvider>
        <Probe />
      </WorkspaceProvider>
    </RevisionProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  handlers.clear();
  api = null;
  mocks.listen.mockImplementation(async (event: string, handler: Handler) => {
    handlers.set(event, handler);
    return () => undefined;
  });
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
  };
});

afterEach(() => {
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});

describe("WorkspaceContext 数据层", () => {
  it("updateSession 用返回值局部更新，不再整表重取", async () => {
    mocks.list.mockResolvedValue([session()]);
    mocks.update.mockResolvedValue(
      session({ label: "上下文 1（改名）", updatedAt: "2026-01-03T00:00:00Z" }),
    );
    renderWorkspace();
    await waitFor(() =>
      expect(screen.getByText("上下文 1")).toBeInTheDocument(),
    );

    await act(async () => {
      await api?.updateSession("w1", { projectId: "p1", label: "上下文 1（改名）" });
    });

    expect(screen.getByText("上下文 1（改名）")).toBeInTheDocument();
    expect(mocks.list).toHaveBeenCalledTimes(1);
  });

  it("deleteSession 从本地列表移除，不额外重取", async () => {
    mocks.list.mockResolvedValue([
      session(),
      session({ id: "w2", label: "上下文 2" }),
    ]);
    mocks.remove.mockResolvedValue(undefined);
    renderWorkspace();
    await waitFor(() =>
      expect(screen.getByText("上下文 2")).toBeInTheDocument(),
    );

    await act(async () => {
      await api?.deleteSession("w1");
    });

    expect(screen.queryByText("上下文 1")).not.toBeInTheDocument();
    expect(mocks.list).toHaveBeenCalledTimes(1);
  });

  it("restoreSession 成功后重新读取列表以对齐最近使用时间", async () => {
    mocks.list
      .mockResolvedValueOnce([session()])
      .mockResolvedValueOnce([
        session({ label: "上下文 1", lastUsedAt: "2026-01-05T00:00:00Z" }),
      ]);
    mocks.restore.mockResolvedValue({
      projectId: "p1",
      projectName: "项目 A",
      toolId: "trae",
      toolName: "Trae",
      pid: 123,
      method: "folderArgument",
      workingDir: "D:\\work\\a",
      arguments: [],
      contextInitialized: false,
    });
    renderWorkspace();
    await waitFor(() =>
      expect(screen.getByText("上下文 1")).toBeInTheDocument(),
    );

    await act(async () => {
      await api?.restoreSession("w1", null);
    });

    expect(mocks.restore).toHaveBeenCalledWith("w1", null);
    expect(mocks.list).toHaveBeenCalledTimes(2);
  });

  it("其它窗口的 data-changed(workspace) 触发重取", async () => {
    mocks.list
      .mockResolvedValueOnce([session()])
      .mockResolvedValueOnce([session(), session({ id: "w2", label: "上下文 2" })]);
    renderWorkspace();
    await waitFor(() =>
      expect(screen.getByText("上下文 1")).toBeInTheDocument(),
    );

    await act(async () => {
      handlers.get("vibeacross://data-changed")?.({
        payload: { domain: "workspace", source: "floating" },
      });
      await Promise.resolve();
    });

    await waitFor(() =>
      expect(screen.getByText("上下文 2")).toBeInTheDocument(),
    );
    expect(mocks.list).toHaveBeenCalledTimes(2);
  });
});

describe("compareWorkspaceSessions 本地排序", () => {
  it("按最近使用倒序、更新次数倒序，从未使用排最后", () => {
    const list = [
      session({ id: "never", updatedAt: "2026-01-01T00:00:00Z" }),
      session({ id: "used-old", lastUsedAt: "2026-01-05T00:00:00Z" }),
      session({ id: "used-new", lastUsedAt: "2026-01-09T00:00:00Z" }),
    ];
    expect(
      [...list].sort(compareWorkspaceSessions).map((item) => item.id),
    ).toEqual(["used-new", "used-old", "never"]);
  });
});
