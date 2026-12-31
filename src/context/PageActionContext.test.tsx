import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import {
  PageActionProvider,
  usePageActions,
  useRegisterPageAction,
  useRegisterPageCommands,
} from "./PageActionContext";
import type { PageCommand } from "./PageActionContext";

function SlotView() {
  const { primary, secondary } = usePageActions();
  return (
    <div>
      <div data-testid="primary">{primary}</div>
      <div data-testid="secondary">{secondary}</div>
    </div>
  );
}

const commands: PageCommand[] = [
  { id: "add", label: "添加项目", run: () => undefined },
];
const PRIMARY_NODE = <button type="button">主操作</button>;
const SECONDARY_NODE = <button type="button">刷新</button>;

function Page() {
  useRegisterPageAction("primary", PRIMARY_NODE);
  useRegisterPageAction("secondary", SECONDARY_NODE);
  useRegisterPageCommands(commands);
  return null;
}

function CommandsView() {
  const { commands: list } = usePageActions();
  return <span data-testid="commands">{list.map((c) => c.label).join(",")}</span>;
}

describe("PageActionContext", () => {
  it("页面注册的主/次操作与命令可被读取，卸载后清空", () => {
    const { rerender } = render(
      <PageActionProvider>
        <SlotView />
        <CommandsView />
        <Page />
      </PageActionProvider>,
    );
    expect(screen.getByRole("button", { name: "主操作" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "刷新" })).toBeInTheDocument();
    expect(screen.getByTestId("commands")).toHaveTextContent("添加项目");

    rerender(
      <PageActionProvider>
        <SlotView />
        <CommandsView />
      </PageActionProvider>,
    );
    expect(
      screen.queryByRole("button", { name: "主操作" }),
    ).not.toBeInTheDocument();
    expect(screen.getByTestId("commands")).toHaveTextContent("");
  });

  it("无 Provider 时注册为空操作且不抛错", () => {
    const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
    render(<Page />);
    expect(log).not.toHaveBeenCalled();
    log.mockRestore();
  });
});
