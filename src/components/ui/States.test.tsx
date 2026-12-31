import { fireEvent, render, screen } from "@testing-library/react";
import { CircleAlert } from "lucide-react";
import { describe, expect, it, vi } from "vitest";
import { Badge } from "./Badge";
import { Card } from "./Card";
import { EmptyState } from "./EmptyState";
import { ErrorState } from "./ErrorState";
import { LoadingState } from "./LoadingState";
import { Notice } from "./Notice";
import { ProgressBar } from "./ProgressBar";
import { Skeleton } from "./Skeleton";

describe("状态与反馈组件", () => {
  it("Badge 支持 info 语气并渲染图标", () => {
    render(
      <Badge tone="info" icon={<span data-testid="badge-icon" />}>
        已同步
      </Badge>,
    );
    expect(screen.getByText("已同步")).toBeInTheDocument();
    expect(screen.getByTestId("badge-icon")).toBeInTheDocument();
  });

  it("Card 渲染内容与交互变体", () => {
    render(
      <Card variant="interactive" padding="lg" data-testid="card">
        <span>卡片内容</span>
      </Card>,
    );
    expect(screen.getByTestId("card")).toHaveTextContent("卡片内容");
  });

  it("Notice 以 status 角色展示标题与正文", () => {
    render(
      <Notice tone="warning" title="注意">
        检测未完成
      </Notice>,
    );
    const notice = screen.getByRole("status");
    expect(notice).toHaveTextContent("注意");
    expect(notice).toHaveTextContent("检测未完成");
  });

  it("EmptyState 渲染图标、标题、说明与操作", () => {
    render(
      <EmptyState
        icon={CircleAlert}
        title="还没有项目"
        description="添加第一个项目"
        action={<button type="button">添加项目</button>}
      />,
    );
    expect(screen.getByText("还没有项目")).toBeInTheDocument();
    expect(screen.getByText("添加第一个项目")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "添加项目" })).toBeInTheDocument();
  });

  it("ErrorState 展示原因、详情并触发重试", () => {
    const onRetry = vi.fn();
    render(
      <ErrorState
        title="读取失败"
        description="无法读取项目列表"
        detail="DB_LOCKED"
        onRetry={onRetry}
        action={<a href="#diagnostics">查看诊断</a>}
      />,
    );
    expect(screen.getByRole("alert")).toHaveTextContent("读取失败");
    expect(screen.getByText("DB_LOCKED")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "重试" }));
    expect(onRetry).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("link", { name: "查看诊断" })).toBeInTheDocument();
  });

  it("LoadingState 使用 status 角色播报文案", () => {
    render(<LoadingState label="加载中…" />);
    expect(screen.getByRole("status")).toHaveTextContent("加载中…");
  });

  it("Skeleton 无内容且按尺寸渲染", () => {
    const { container } = render(<Skeleton width={120} height={20} radius="pill" />);
    const skeleton = container.firstElementChild as HTMLElement;
    expect(skeleton).toHaveAttribute("aria-hidden", "true");
    expect(skeleton).toHaveStyle({ width: "120px", height: "20px" });
  });

  it("ProgressBar 区分确定态与不确定态", () => {
    const { rerender } = render(<ProgressBar value={40} label="备份进度" />);
    const determinate = screen.getByRole("progressbar", { name: "备份进度" });
    expect(determinate).toHaveAttribute("aria-valuenow", "40");

    rerender(<ProgressBar label="备份进度" />);
    const indeterminate = screen.getByRole("progressbar", { name: "备份进度" });
    expect(indeterminate).not.toHaveAttribute("aria-valuenow");
  });
});
