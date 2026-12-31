import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { Button } from "./Button";

describe("Button", () => {
  it("默认 type=button，渲染文案与图标", () => {
    render(
      <Button icon={<span data-testid="icon" />}>保存</Button>,
    );
    const button = screen.getByRole("button", { name: "保存" });
    expect(button).toHaveAttribute("type", "button");
    expect(screen.getByTestId("icon")).toBeInTheDocument();
  });

  it("loading 时禁用、标记 aria-busy 且不触发点击", () => {
    const onClick = vi.fn();
    render(
      <Button variant="primary" loading onClick={onClick}>
        保存中
      </Button>,
    );
    const button = screen.getByRole("button", { name: "保存中" });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("aria-busy", "true");
    expect(button).toHaveAttribute("data-loading", "true");
    fireEvent.click(button);
    expect(onClick).not.toHaveBeenCalled();
  });

  it("支持 text 与 danger 变体及 small 尺寸", () => {
    render(
      <>
        <Button variant="text" size="sm">
          清除筛选
        </Button>
        <Button variant="danger">删除</Button>
      </>,
    );
    expect(
      screen.getByRole("button", { name: "清除筛选" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "删除" })).toBeInTheDocument();
  });
});
