import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { ConfirmDialog } from "./ConfirmDialog";
import { Dialog } from "./Dialog";
import { Drawer } from "./Drawer";
import { Menu } from "./Menu";

describe("Dialog", () => {
  it("打开时渲染模态对话框，Esc 关闭并归还焦点", () => {
    const onClose = vi.fn();
    function Harness() {
      const [open, setOpen] = useState(false);
      return (
        <>
          <button type="button" onClick={() => setOpen(true)}>
            打开
          </button>
          <Dialog
            open={open}
            title="标题"
            description="说明"
            onClose={() => {
              onClose();
              setOpen(false);
            }}
          >
            正文
          </Dialog>
        </>
      );
    }
    render(<Harness />);
    const trigger = screen.getByRole("button", { name: "打开" });
    trigger.focus();
    fireEvent.click(trigger);

    const dialog = screen.getByRole("dialog");
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(screen.getByText("正文")).toBeInTheDocument();
    expect(dialog).toHaveAccessibleName("标题");
    expect(dialog).toHaveAccessibleDescription("说明");

    fireEvent.keyDown(document, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it("点击遮罩关闭", () => {
    const onClose = vi.fn();
    render(
      <Dialog open title="标题" onClose={onClose}>
        正文
      </Dialog>,
    );
    const overlay = screen.getByRole("dialog").parentElement as HTMLElement;
    fireEvent.mouseDown(overlay);
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});

describe("ConfirmDialog", () => {
  it("初始焦点在取消按钮，确认触发回调", () => {
    const onConfirm = vi.fn();
    const onClose = vi.fn();
    render(
      <ConfirmDialog
        open
        title="删除项目"
        tone="danger"
        onConfirm={onConfirm}
        onClose={onClose}
      >
        将删除记录
      </ConfirmDialog>,
    );
    const cancel = screen.getByRole("button", { name: "取消" });
    expect(cancel).toHaveFocus();
    fireEvent.click(screen.getByRole("button", { name: "确认" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
  });

  it("busy 时禁用操作并显示处理中", () => {
    render(
      <ConfirmDialog
        open
        busy
        title="删除项目"
        onConfirm={() => undefined}
        onClose={() => undefined}
      >
        将删除记录
      </ConfirmDialog>,
    );
    const confirm = screen.getByRole("button", { name: "处理中…" });
    expect(confirm).toBeDisabled();
    expect(confirm).toHaveAttribute("aria-busy", "true");
    expect(screen.getByRole("button", { name: "取消" })).toBeDisabled();
  });
});

describe("Drawer", () => {
  it("渲染抽屉并可 Esc 关闭", () => {
    const onClose = vi.fn();
    render(
      <Drawer open title="项目详情" subtitle="/path" onClose={onClose}>
        内容
      </Drawer>,
    );
    const drawer = screen.getByRole("dialog", { name: "项目详情" });
    expect(drawer).toHaveAttribute("aria-modal", "true");
    fireEvent.keyDown(document, { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});

describe("Menu", () => {
  it("点击触发按钮打开菜单并执行菜单项", async () => {
    const onSelect = vi.fn();
    render(
      <Menu
        label="更多操作"
        items={[
          {
            label: "打开目录",
            onSelect,
          },
        ]}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "更多操作" }));
    const item = await waitFor(() => screen.getByRole("menuitem", { name: "打开目录" }));
    fireEvent.click(item);
    expect(onSelect).toHaveBeenCalledTimes(1);
  });
});
