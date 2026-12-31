import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SegmentedControl } from "./SegmentedControl";
import { Tabs } from "./Tabs";
import { ToastProvider, useToast } from "./Toast";
import { Tooltip } from "./Tooltip";

afterEach(() => {
  vi.useRealTimers();
});

describe("Tabs", () => {
  const items = [
    { value: "all", label: "全部", count: 3 },
    { value: "todo", label: "待办", count: 2 },
    { value: "done", label: "已完成", disabled: true },
  ] as const;

  it("点击切换并标记选中态", () => {
    const onChange = vi.fn();
    render(<Tabs items={[...items]} value="all" onChange={onChange} ariaLabel="任务筛选" />);
    const all = screen.getByRole("tab", { name: "全部 3" });
    expect(all).toHaveAttribute("aria-selected", "true");
    fireEvent.click(screen.getByRole("tab", { name: "待办 2" }));
    expect(onChange).toHaveBeenCalledWith("todo");
  });

  it("方向键跳过禁用项并移动焦点", () => {
    const onChange = vi.fn();
    render(<Tabs items={[...items]} value="all" onChange={onChange} ariaLabel="任务筛选" />);
    const first = screen.getByRole("tab", { name: "全部 3" });
    const second = screen.getByRole("tab", { name: "待办 2" });
    first.focus();
    fireEvent.keyDown(first, { key: "ArrowRight" });
    expect(onChange).toHaveBeenCalledWith("todo");
    expect(second).toHaveFocus();
  });
});

describe("SegmentedControl", () => {
  it("渲染选项并通过 aria-pressed 表达选中", () => {
    const onChange = vi.fn();
    render(
      <SegmentedControl
        ariaLabel="主题"
        value="midnight"
        onChange={onChange}
        options={[
          { value: "midnight", label: "午夜" },
          { value: "cloud", label: "云白" },
        ]}
      />,
    );
    expect(screen.getByRole("button", { name: "午夜" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    fireEvent.click(screen.getByRole("button", { name: "云白" }));
    expect(onChange).toHaveBeenCalledWith("cloud");
  });
});

describe("Tooltip", () => {
  it("悬停延迟 400ms 显示并通过 aria-describedby 关联", () => {
    vi.useFakeTimers();
    render(
      <Tooltip content="复制路径">
        <button type="button">图标</button>
      </Tooltip>,
    );
    const trigger = screen.getByRole("button", { name: "图标" });
    fireEvent.mouseEnter(trigger);
    act(() => {
      vi.advanceTimersByTime(399);
    });
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
    act(() => {
      vi.advanceTimersByTime(1);
    });
    const tooltip = screen.getByRole("tooltip");
    expect(tooltip).toHaveTextContent("复制路径");
    expect(trigger).toHaveAttribute("aria-describedby", tooltip.id);

    fireEvent.mouseLeave(trigger);
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
  });
});

function ToastHarness() {
  const { showToast } = useToast();
  return (
    <>
      <button
        type="button"
        onClick={() => showToast({ tone: "success", message: "已保存" })}
      >
        成功
      </button>
      <button
        type="button"
        onClick={() => showToast({ tone: "danger", message: "保存失败" })}
      >
        失败
      </button>
    </>
  );
}

describe("Toast", () => {
  it("成功提示 4 秒后自动消失，失败提示常驻并可手动关闭", () => {
    vi.useFakeTimers();
    render(
      <ToastProvider>
        <ToastHarness />
      </ToastProvider>,
    );
    fireEvent.click(screen.getByRole("button", { name: "成功" }));
    expect(screen.getByRole("status")).toHaveTextContent("已保存");
    act(() => {
      vi.advanceTimersByTime(3999);
    });
    expect(screen.getByText("已保存")).toBeInTheDocument();
    act(() => {
      vi.advanceTimersByTime(1);
    });
    expect(screen.queryByText("已保存")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "失败" }));
    act(() => {
      vi.advanceTimersByTime(10000);
    });
    expect(screen.getByRole("alert")).toHaveTextContent("保存失败");
    fireEvent.click(screen.getByRole("button", { name: "关闭" }));
    expect(screen.queryByText("保存失败")).not.toBeInTheDocument();
  });

  it("最多同时保留 3 条", () => {
    render(
      <ToastProvider>
        <ToastHarness />
      </ToastProvider>,
    );
    for (let index = 0; index < 4; index += 1) {
      fireEvent.click(screen.getByRole("button", { name: "成功" }));
    }
    expect(screen.getAllByRole("status")).toHaveLength(3);
  });
});
