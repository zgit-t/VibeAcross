import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Checkbox } from "./Checkbox";
import { Input } from "./Input";
import { SearchInput } from "./SearchInput";
import { SelectField } from "./SelectField";
import { Switch } from "./Switch";
import { TextField } from "./TextField";

describe("基础表单控件", () => {
  it("Input 通过 invalid 标记 aria-invalid", () => {
    const { rerender } = render(<Input aria-label="名称" />);
    expect(screen.getByRole("textbox", { name: "名称" })).not.toHaveAttribute(
      "aria-invalid",
    );
    rerender(<Input aria-label="名称" invalid />);
    expect(screen.getByRole("textbox", { name: "名称" })).toHaveAttribute(
      "aria-invalid",
      "true",
    );
  });

  it("TextField 关联标签、错误与提示", () => {
    const { rerender } = render(
      <TextField label="项目名称" hint="最多 60 字" />,
    );
    const input = screen.getByLabelText("项目名称");
    expect(input).toHaveAccessibleDescription("最多 60 字");

    rerender(
      <TextField label="项目名称" hint="最多 60 字" error="名称重复" />,
    );
    expect(input).toHaveAttribute("aria-invalid", "true");
    expect(input).toHaveAccessibleDescription("名称重复");
    expect(screen.getByText("名称重复")).toBeInTheDocument();
  });

  it("SelectField 渲染选项并上报变更，错误态标记 aria-invalid", () => {
    const onChange = vi.fn();
    render(
      <SelectField
        label="默认工具"
        value="a"
        error="请选择"
        options={[
          { value: "a", label: "工具 A" },
          { value: "b", label: "工具 B" },
        ]}
        onChange={onChange}
      />,
    );
    const select = screen.getByLabelText("默认工具");
    expect(select).toHaveAttribute("aria-invalid", "true");
    expect(screen.getByRole("option", { name: "工具 B" })).toBeInTheDocument();
    fireEvent.change(select, { target: { value: "b" } });
    expect(onChange).toHaveBeenCalledTimes(1);
  });

  it("SearchInput 有值时显示清除按钮并回传空串", () => {
    const onChange = vi.fn();
    const { rerender } = render(
      <SearchInput value="" onChange={onChange} />,
    );
    expect(
      screen.queryByRole("button", { name: "清除搜索" }),
    ).not.toBeInTheDocument();

    rerender(<SearchInput value="abc" onChange={onChange} />);
    const clear = screen.getByRole("button", { name: "清除搜索" });
    fireEvent.click(clear);
    expect(onChange).toHaveBeenCalledWith("");
  });

  it("Checkbox 支持选中、不确定态与标签点击", () => {
    const onChange = vi.fn();
    const { rerender } = render(
      <Checkbox checked={false} onChange={onChange} label="自动更新" />,
    );
    const checkbox = screen.getByRole("checkbox", { name: "自动更新" });
    expect(checkbox).not.toBeChecked();
    fireEvent.click(checkbox);
    expect(onChange).toHaveBeenCalledWith(true);

    rerender(<Checkbox checked indeterminate onChange={onChange} label="部分" />);
    const mixed = screen.getByRole("checkbox", { name: "部分" });
    expect((mixed as HTMLInputElement).indeterminate).toBe(true);
  });

  it("Switch 切换 aria-checked", () => {
    const onChange = vi.fn();
    render(
      <Switch
        checked={false}
        onChange={onChange}
        label="启动时恢复"
        description="恢复上次工作上下文"
      />,
    );
    const toggle = screen.getByRole("switch", { name: "启动时恢复" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenCalledWith(true);
  });
});
