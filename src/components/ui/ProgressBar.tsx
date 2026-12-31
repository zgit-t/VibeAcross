import styles from "./ProgressBar.module.css";

interface ProgressBarProps {
  /** 确定进度 0–100；省略或 indeterminate 时为不确定态。 */
  value?: number;
  indeterminate?: boolean;
  /** 可访问名称。 */
  label?: string;
  className?: string;
}

/**
 * 2 px 进度条（D1.8 §1.5）：不确定态在 surface-active 轨道上循环；
 * 确定态按百分比展示（备份 / 更新下载）。
 */
export function ProgressBar({
  value,
  indeterminate = value === undefined,
  label,
  className,
}: ProgressBarProps) {
  const clamped =
    value === undefined ? undefined : Math.min(100, Math.max(0, value));
  const isIndeterminate = indeterminate || clamped === undefined;

  return (
    <div
      className={[styles.track, isIndeterminate ? styles.indeterminate : "", className ?? ""]
        .filter(Boolean)
        .join(" ")}
      role="progressbar"
      aria-label={label}
      aria-valuemin={isIndeterminate ? undefined : 0}
      aria-valuemax={isIndeterminate ? undefined : 100}
      aria-valuenow={isIndeterminate ? undefined : Math.round(clamped)}
    >
      <div
        className={styles.bar}
        style={isIndeterminate ? undefined : { width: `${clamped}%` }}
      />
    </div>
  );
}
