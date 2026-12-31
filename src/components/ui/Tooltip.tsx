import { cloneElement, useEffect, useId, useRef, useState } from "react";
import type { ReactElement, ReactNode } from "react";
import styles from "./Tooltip.module.css";

interface TooltipProps {
  content: ReactNode;
  children: ReactElement<{ "aria-describedby"?: string }>;
  side?: "top" | "bottom";
  /** 延迟出现（毫秒），默认 400（D1.8 §1.5）。 */
  delay?: number;
}

/**
 * 文字提示（D1.8 §1.5）：延迟 400 ms，surface-raised + 1 px 描边 +
 * 圆角 6 + shadow-1，12 px；不承载唯一关键信息。
 */
export function Tooltip({
  content,
  children,
  side = "top",
  delay = 400,
}: TooltipProps) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const timer = useRef<number | null>(null);

  function clearTimer() {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  }

  function show() {
    clearTimer();
    timer.current = window.setTimeout(() => setOpen(true), delay);
  }

  function hide() {
    clearTimer();
    setOpen(false);
  }

  useEffect(() => clearTimer, []);

  const existing = children.props["aria-describedby"];
  const describedBy = [existing, open ? id : undefined]
    .filter(Boolean)
    .join(" ");

  return (
    <span
      className={styles.wrapper}
      onMouseEnter={show}
      onMouseLeave={hide}
      onFocus={show}
      onBlur={hide}
    >
      {cloneElement(children, {
        "aria-describedby": describedBy || undefined,
      })}
      {open && (
        <span
          id={id}
          role="tooltip"
          className={`${styles.tooltip} ${side === "bottom" ? styles.bottom : ""}`}
        >
          {content}
        </span>
      )}
    </span>
  );
}
