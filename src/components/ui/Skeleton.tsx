import type { CSSProperties } from "react";
import styles from "./Skeleton.module.css";

interface SkeletonProps {
  width?: CSSProperties["width"];
  height?: CSSProperties["height"];
  radius?: "xs" | "sm" | "md" | "pill" | "circle";
  className?: string;
}

/**
 * 骨架占位（D1.8 §1.5）：surface-active 色块，1.2 s 透明度 0.5↔0.9 呼吸；
 * 尺寸与真实内容一致，避免布局跳动。
 */
export function Skeleton({
  width,
  height = 16,
  radius = "xs",
  className,
}: SkeletonProps) {
  return (
    <span
      aria-hidden="true"
      className={[styles.skeleton, styles[radius], className ?? ""]
        .filter(Boolean)
        .join(" ")}
      style={{ width, height }}
    />
  );
}
