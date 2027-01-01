import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  DATA_CHANGED_EVENT,
  RevisionProvider,
  parseDataChanged,
  useRevision,
} from "./RevisionContext";

const mocks = vi.hoisted(() => ({
  listen: vi.fn(),
  unlisten: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: mocks.listen,
}));

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();

let snapshot = { value: null as ReturnType<typeof useRevision> | null };

function Probe() {
  snapshot.value = useRevision();
  const { revisions, externalRevisions } = snapshot.value;
  return (
    <div>
      <span data-testid="projects">{revisions.projects}</span>
      <span data-testid="sessions">{revisions.sessions}</span>
      <span data-testid="tasks">{revisions.tasks}</span>
      <span data-testid="tools">{revisions.tools}</span>
      <span data-testid="workspace">{revisions.workspace}</span>
      <span data-testid="settings">{revisions.settings}</span>
      <span data-testid="external-tasks">{externalRevisions.tasks}</span>
      <button type="button" onClick={() => snapshot.value?.bumpDomain("tasks")}>
        任务变更
      </button>
      <button type="button" onClick={() => snapshot.value?.bumpRevision()}>
        全部变更
      </button>
    </div>
  );
}

let visibility: DocumentVisibilityState = "visible";

function setVisibility(next: DocumentVisibilityState) {
  visibility = next;
}

async function renderProvider() {
  render(
    <RevisionProvider>
      <Probe />
    </RevisionProvider>,
  );
  // 等待异步 listen 注册完成。
  await act(async () => {
    await Promise.resolve();
  });
}

async function emitDataChanged(payload: unknown) {
  await act(async () => {
    const handler = handlers.get(DATA_CHANGED_EVENT);
    handler?.({ payload });
    await Promise.resolve();
  });
}

beforeEach(() => {
  vi.clearAllMocks();
  handlers.clear();
  snapshot = { value: null };
  visibility = "visible";
  Object.defineProperty(document, "visibilityState", {
    configurable: true,
    get: () => visibility,
  });
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" } },
  };
  mocks.listen.mockImplementation(
    async (event: string, handler: Handler) => {
      handlers.set(event, handler);
      return mocks.unlisten;
    },
  );
});

afterEach(() => {
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});

describe("parseDataChanged", () => {
  it("接受 {domain, source} 且来源不是自身窗口", () => {
    expect(
      parseDataChanged({ domain: "tasks", source: "floating" }, "main"),
    ).toEqual({ domain: "tasks", source: "floating" });
    expect(
      parseDataChanged({ domain: "settings", source: "backend" }, "main"),
    ).toEqual({ domain: "settings", source: "backend" });
  });

  it("自身来源视为回声忽略", () => {
    expect(
      parseDataChanged({ domain: "tasks", source: "main" }, "main"),
    ).toBeNull();
  });

  it("非法载荷忽略：未知域、缺来源、非对象", () => {
    expect(parseDataChanged({ domain: "unknown", source: "floating" }, "main")).toBeNull();
    expect(parseDataChanged({ domain: "tasks" }, "main")).toBeNull();
    expect(parseDataChanged({ domain: "tasks", source: "" }, "main")).toBeNull();
    expect(parseDataChanged(null, "main")).toBeNull();
    expect(parseDataChanged("tasks", "main")).toBeNull();
  });
});

describe("RevisionProvider 域级版本号", () => {
  it("bumpDomain 只递增对应域；bumpRevision 递增全部域（兼容）", async () => {
    await renderProvider();

    await act(async () => {
      screen.getByRole("button", { name: "任务变更" }).click();
    });
    expect(screen.getByTestId("tasks")).toHaveTextContent("1");
    expect(screen.getByTestId("projects")).toHaveTextContent("0");
    expect(screen.getByTestId("external-tasks")).toHaveTextContent("0");

    await act(async () => {
      screen.getByRole("button", { name: "全部变更" }).click();
    });
    for (const domain of [
      "projects",
      "sessions",
      "tools",
      "workspace",
      "settings",
    ]) {
      expect(screen.getByTestId(domain)).toHaveTextContent("1");
    }
    expect(screen.getByTestId("tasks")).toHaveTextContent("2");
  });

  it("自身窗口来源的 data-changed 被忽略（重取 0 次）", async () => {
    await renderProvider();
    expect(mocks.listen).toHaveBeenCalledWith(
      DATA_CHANGED_EVENT,
      expect.any(Function),
    );

    await emitDataChanged({ domain: "sessions", source: "main" });
    expect(screen.getByTestId("sessions")).toHaveTextContent("0");
    expect(screen.getByTestId("external-tasks")).toHaveTextContent("0");
  });

  it("其它来源且可见时立即递增该域并记录外部版本号", async () => {
    await renderProvider();

    await emitDataChanged({ domain: "tasks", source: "floating" });
    expect(screen.getByTestId("tasks")).toHaveTextContent("1");
    expect(screen.getByTestId("external-tasks")).toHaveTextContent("1");
    expect(screen.getByTestId("projects")).toHaveTextContent("0");
    expect(screen.getByTestId("external-tasks")).toHaveTextContent("1");
  });

  it("不可见时先标脏，恢复可见后统一提交", async () => {
    await renderProvider();
    setVisibility("hidden");

    await emitDataChanged({ domain: "tasks", source: "floating" });
    await emitDataChanged({ domain: "tasks", source: "backend" });
    expect(screen.getByTestId("tasks")).toHaveTextContent("0");

    setVisibility("visible");
    await act(async () => {
      document.dispatchEvent(new Event("visibilitychange"));
    });
    // 同一域多次标脏只提交一次。
    expect(screen.getByTestId("tasks")).toHaveTextContent("1");
    expect(screen.getByTestId("external-tasks")).toHaveTextContent("1");
  });

  it("非法载荷不改变任何域", async () => {
    await renderProvider();
    await emitDataChanged({ domain: "nope", source: "floating" });
    await emitDataChanged({ domain: "tasks" });
    await emitDataChanged(null);
    expect(screen.getByTestId("tasks")).toHaveTextContent("0");
  });

  it("卸载时注销监听", async () => {
    const { unmount } = render(
      <RevisionProvider>
        <Probe />
      </RevisionProvider>,
    );
    await act(async () => {
      await Promise.resolve();
    });
    unmount();
    expect(mocks.unlisten).toHaveBeenCalledTimes(1);
  });
});
