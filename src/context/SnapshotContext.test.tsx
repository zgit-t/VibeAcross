import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { WorkspaceSnapshot } from "../services/snapshot";
import { RevisionProvider, useRevision } from "./RevisionContext";
import { SnapshotProvider, useWorkspaceSnapshot } from "./SnapshotContext";

const mocks = vi.hoisted(() => ({
  getWorkspaceSnapshot: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("../services/snapshot", () => ({
  getWorkspaceSnapshot: mocks.getWorkspaceSnapshot,
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: mocks.listen,
}));

function sampleSnapshot(overrides: Partial<WorkspaceSnapshot> = {}): WorkspaceSnapshot {
  return {
    generatedAt: "2026-12-31T10:00:00Z",
    counts: { projects: 1, sessions: 2, openTasks: 3, toolsReady: 4 },
    recentProjects: [],
    lastWorkspace: null,
    taskStats: { todo: 1, inProgress: 2, done: 3, total: 6, overdue: 0 },
    recentSessions: [],
    toolSummary: {
      total: 8,
      ready: 2,
      defaultToolId: null,
      defaultToolName: null,
      lastDetectionAt: null,
      tools: [],
    },
    ...overrides,
  };
}

function Consumer({ label }: { label: string }) {
  const { snapshot, loading, error } = useWorkspaceSnapshot();
  return (
    <div>
      <span data-testid={`${label}-projects`}>
        {snapshot ? snapshot.counts.projects : "none"}
      </span>
      <span data-testid={`${label}-loading`}>{String(loading)}</span>
      <span data-testid={`${label}-error`}>{error ?? ""}</span>
    </div>
  );
}

function Bumper() {
  const { bumpDomain } = useRevision();
  return (
    <button type="button" onClick={() => bumpDomain("tasks")}>
      任务变更
    </button>
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  mocks.listen.mockResolvedValue(() => undefined);
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
  };
});

afterEach(() => {
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});

describe("SnapshotProvider / useWorkspaceSnapshot", () => {
  it("没有消费者时不请求快照", async () => {
    render(
      <RevisionProvider>
        <SnapshotProvider>
          <div>无消费方</div>
        </SnapshotProvider>
      </RevisionProvider>,
    );
    await act(async () => {
      await Promise.resolve();
    });
    expect(mocks.getWorkspaceSnapshot).not.toHaveBeenCalled();
  });

  it("多个消费者共用同一次请求，展示快照数据", async () => {
    let resolveSnapshot: (value: WorkspaceSnapshot) => void = () => undefined;
    mocks.getWorkspaceSnapshot.mockImplementation(
      () =>
        new Promise<WorkspaceSnapshot>((resolve) => {
          resolveSnapshot = resolve;
        }),
    );
    render(
      <RevisionProvider>
        <SnapshotProvider>
          <Consumer label="a" />
          <Consumer label="b" />
        </SnapshotProvider>
      </RevisionProvider>,
    );

    await waitFor(() =>
      expect(mocks.getWorkspaceSnapshot).toHaveBeenCalledTimes(1),
    );
    expect(screen.getByTestId("a-loading")).toHaveTextContent("true");

    await act(async () => {
      resolveSnapshot(sampleSnapshot({ counts: { projects: 7, sessions: 0, openTasks: 0, toolsReady: 0 } }));
    });
    await waitFor(() => {
      expect(screen.getByTestId("a-projects")).toHaveTextContent("7");
      expect(screen.getByTestId("b-projects")).toHaveTextContent("7");
      expect(screen.getByTestId("a-loading")).toHaveTextContent("false");
    });
    expect(mocks.getWorkspaceSnapshot).toHaveBeenCalledTimes(1);
  });

  it("任一业务域版本变化后刷新快照", async () => {
    mocks.getWorkspaceSnapshot.mockResolvedValue(sampleSnapshot());
    render(
      <RevisionProvider>
        <SnapshotProvider>
          <Consumer label="a" />
          <Bumper />
        </SnapshotProvider>
      </RevisionProvider>,
    );
    await waitFor(() =>
      expect(screen.getByTestId("a-projects")).toHaveTextContent("1"),
    );
    expect(mocks.getWorkspaceSnapshot).toHaveBeenCalledTimes(1);

    mocks.getWorkspaceSnapshot.mockResolvedValue(
      sampleSnapshot({ counts: { projects: 2, sessions: 0, openTasks: 0, toolsReady: 0 } }),
    );
    fireEvent.click(screen.getByRole("button", { name: "任务变更" }));
    await waitFor(() =>
      expect(screen.getByTestId("a-projects")).toHaveTextContent("2"),
    );
    expect(mocks.getWorkspaceSnapshot).toHaveBeenCalledTimes(2);
  });

  it("读取失败时展示错误文案", async () => {
    mocks.getWorkspaceSnapshot.mockRejectedValueOnce(new Error("数据库繁忙"));
    render(
      <RevisionProvider>
        <SnapshotProvider>
          <Consumer label="a" />
        </SnapshotProvider>
      </RevisionProvider>,
    );
    await waitFor(() =>
      expect(screen.getByTestId("a-error")).toHaveTextContent("数据库繁忙"),
    );
    expect(screen.getByTestId("a-projects")).toHaveTextContent("none");
  });

  it("非桌面运行时不请求快照", async () => {
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
    render(
      <RevisionProvider>
        <SnapshotProvider>
          <Consumer label="a" />
        </SnapshotProvider>
      </RevisionProvider>,
    );
    await act(async () => {
      await Promise.resolve();
    });
    expect(mocks.getWorkspaceSnapshot).not.toHaveBeenCalled();
  });
});
