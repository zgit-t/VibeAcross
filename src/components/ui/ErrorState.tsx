import { CircleAlert, RotateCw } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "../../i18n/translate";
import { Button } from "./Button";
import styles from "./ErrorState.module.css";

interface ErrorStateProps {
  title: string;
  description?: string;
  /** 技术原因（可选，等宽展示）。 */
  detail?: string;
  onRetry?: () => void;
  retryLabel?: string;
  /** 附加操作，例如「查看诊断」文字链接。 */
  action?: ReactNode;
  /** 区域级错误使用 compact，不撑满整块内容。 */
  compact?: boolean;
}

/** 错误状态（D1.8 §1.5）：danger 图标 + 标题 + 原因 + 重试主按钮。 */
export function ErrorState({
  title,
  description,
  detail,
  onRetry,
  retryLabel = t("common.retry"),
  action,
  compact = false,
}: ErrorStateProps) {
  return (
    <div
      className={`${styles.error} ${compact ? styles.compact : ""}`}
      role="alert"
    >
      <CircleAlert
        className={styles.icon}
        size={compact ? 18 : 20}
        aria-hidden="true"
      />
      <p className={styles.title}>{title}</p>
      {description && <p className={styles.description}>{description}</p>}
      {detail && <pre className={styles.detail}>{detail}</pre>}
      {(onRetry || action) && (
        <div className={styles.actions}>
          {onRetry && (
            <Button
              variant="primary"
              size="sm"
              icon={<RotateCw size={14} aria-hidden="true" />}
              onClick={onRetry}
            >
              {retryLabel}
            </Button>
          )}
          {action}
        </div>
      )}
    </div>
  );
}
