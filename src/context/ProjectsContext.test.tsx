import { act, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Project } from "../types/domain";
import { isBackendError } from "../services/backend";
import { RevisionProvider } from "./RevisionContext";
import { ProjectsProvider, sortProjects, useProjects } from "./ProjectsContext";

const mocks = vi.hoisted(() => ({
  listProjects: vi.fn(),
  renameProject: vi.fn(),
  removeProject: vi.fn(),
  listen: vi.fn(),
}));

vi.mock("../services/projects", () => ({
  listProjects: mocks.listProjects,
  createProject: vi.fn(),
  importProject: vi.fn(),
  getProject: vi.fn(),
  renameProject: mocks.renameProject,
  updateProjectDescription: vi.fn(),
  setProjectFavorite: vi.fn(),
  touchProjectOpened: vi.fn(),
  relocateProject: vi.fn(),
  removeProject: mocks.removeProject,
  setProjectTool: vi.fn(),
  launchProject: vi.fn(),
  checkProjectHealth: vi.fn(),
  openProjectDir: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: mocks.listen,
}));

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();

function project(overrides: Partial<Project> = {}): Project {
  return {
    id: "p1",
    name: "项目 A",
    path: "D:\\work\\a",
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-02T00:00:00Z",
    lastOpenedAt: null,
    description: null,
    isFavorite: false,
    defaultToolId: null,
    pathExists: true,
    ...overrides,
  };
}

let api: ReturnType<typeof useProjects> | null = null;

function Probe() {
  api = useProjects();
  return (
    <ul>
      {api.projects.map((item) => (
        <li key={item.id}>{item.name}</li>
      ))}
    </ul>
  );
}

function renderProjects() {
  return render(
    <RevisionProvider>
      <ProjectsProvider>
        <Probe />
      </ProjectsProvider>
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

describe("ProjectsContext 数据层", () => {
  it("消费者挂载时 ensureLoaded 只读取一次", async () => {
    mocks.listProjects.mockResolvedValue([project()]);
    renderProjects();

    await waitFor(() => expect(screen.getByText("项目 A")).toBeInTheDocument());
    expect(mocks.listProjects).toHaveBeenCalledTimes(1);
    expect(mocks.listProjects).toHaveBeenCalledWith("recent");
  });

  it("renameProject 用返回值局部更新，不再整表重取", async () => {
    mocks.listProjects.mockResolvedValue([project()]);
    mocks.renameProject.mockResolvedValue(
      project({ name: "项目 A（新）", updatedAt: "2026-01-03T00:00:00Z" }),
    );
    renderProjects();
    await waitFor(() => expect(screen.getByText("项目 A")).toBeInTheDocument());

    await act(async () => {
      await api?.renameProject("p1", "项目 A（新）");
    });

    expect(screen.getByText("项目 A（新）")).toBeInTheDocument();
    expect(mocks.listProjects).toHaveBeenCalledTimes(1);
    expect(mocks.renameProject).toHaveBeenCalledWith("p1", "项目 A（新）");
  });

  it("remove 从本地列表移除，不额外重取", async () => {
    mocks.listProjects.mockResolvedValue([
      project(),
      project({ id: "p2", name: "项目 B", path: "D:\\work\\b" }),
    ]);
    mocks.removeProject.mockResolvedValue(undefined);
    renderProjects();
    await waitFor(() => expect(screen.getByText("项目 B")).toBeInTheDocument());

    await act(async () => {
      await api?.remove("p1");
    });

    expect(screen.queryByText("项目 A")).not.toBeInTheDocument();
    expect(screen.getByText("项目 B")).toBeInTheDocument();
    expect(mocks.listProjects).toHaveBeenCalledTimes(1);
  });

  it("写操作失败时保留后端错误对象原样向上抛", async () => {
    mocks.listProjects.mockResolvedValue([project()]);
    const conflict = { code: "CONFLICT_STALE", message: "项目已被其它窗口修改。" };
    mocks.renameProject.mockRejectedValue(conflict);
    renderProjects();
    await waitFor(() => expect(screen.getByText("项目 A")).toBeInTheDocument());

    let caught: unknown;
    await act(async () => {
      try {
        await api?.renameProject("p1", "改名");
      } catch (error) {
        caught = error;
      }
    });

    expect(caught).toBe(conflict);
    expect(isBackendError(caught)).toBe(true);
    expect(screen.getByText("项目 A")).toBeInTheDocument();
  });

  it("其它窗口的 data-changed(projects) 触发重取", async () => {
    mocks.listProjects
      .mockResolvedValueOnce([project()])
      .mockResolvedValueOnce([project(), project({ id: "p2", name: "项目 B", path: "D:\\work\\b" })]);
    renderProjects();
    await waitFor(() => expect(screen.getByText("项目 A")).toBeInTheDocument());
    expect(mocks.listProjects).toHaveBeenCalledTimes(1);

    await act(async () => {
      handlers.get("vibeacross://data-changed")?.({
        payload: { domain: "projects", source: "floating" },
      });
      await Promise.resolve();
    });

    await waitFor(() => expect(screen.getByText("项目 B")).toBeInTheDocument());
    expect(mocks.listProjects).toHaveBeenCalledTimes(2);
  });
});

describe("sortProjects 本地排序", () => {
  it("name 按名称不区分大小写升序", () => {
    const list = [
      project({ id: "b", name: "beta" }),
      project({ id: "a", name: "Alpha" }),
      project({ id: "c", name: "gamma" }),
    ];
    expect(sortProjects(list, "name").map((p) => p.id)).toEqual(["a", "b", "c"]);
  });

  it("created 按创建时间倒序", () => {
    const list = [
      project({ id: "old", createdAt: "2026-01-01T00:00:00Z" }),
      project({ id: "new", createdAt: "2026-03-01T00:00:00Z" }),
    ];
    expect(sortProjects(list, "created").map((p) => p.id)).toEqual([
      "new",
      "old",
    ]);
  });

  it("recent 按最近访问倒序，从未访问的排最后并按创建时间倒序", () => {
    const list = [
      project({ id: "never-old", createdAt: "2026-01-01T00:00:00Z" }),
      project({ id: "never-new", createdAt: "2026-02-01T00:00:00Z" }),
      project({ id: "opened-old", lastOpenedAt: "2026-01-05T00:00:00Z" }),
      project({ id: "opened-new", lastOpenedAt: "2026-01-09T00:00:00Z" }),
    ];
    expect(sortProjects(list, "recent").map((p) => p.id)).toEqual([
      "opened-new",
      "opened-old",
      "never-new",
      "never-old",
    ]);
  });
});
