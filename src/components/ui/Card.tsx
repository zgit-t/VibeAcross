import type { HTMLAttributes } from "react";
import styles from "./Card.module.css";

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  /** interactive 用于可点击卡片（hover surface-hover + border-strong）。 */
  variant?: "default" | "interactive";
  padding?: "md" | "lg";
}

/** 卡片（D1.8 §1.5）：surface 底 + 1 px 描边 + 圆角 8，padding 16 / 20。 */
export function Card({
  variant = "default",
  padding = "md",
  className,
  ...rest
}: CardProps) {
  const classes = [
    styles.card,
    variant === "interactive" ? styles.interactive : "",
    padding === "lg" ? styles.lg : styles.md,
    className ?? "",
  ]
    .filter(Boolean)
    .join(" ");

  return <div className={classes} {...rest} />;
}
