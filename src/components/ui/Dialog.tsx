import { X } from "lucide-react";
import { useId, useRef } from "react";
import type { ReactNode, RefObject } from "react";
import { createPortal } from "react-dom";
import { t } from "../../i18n/translate";
import { IconButton } from "./IconButton";
import { useFocusTrap } from "./useFocusTrap";
import styles from "./Dialog.module.css";

export interface DialogProps {
  open: boolean;
  title: string;
  description?: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
  /** sm 440（确认对话框）/ md 540 / lg 680（长表单）。 */
  size?: "sm" | "md" | "lg";
  /** 标题旁的语义图标（确认对话框使用）。 */
  icon?: ReactNode;
  iconTone?: "danger" | "info";
  /** 打开时优先聚焦的元素（确认对话框聚焦「取消」）。 */
  initialFocusRef?: RefObject<HTMLElement | null>;
}

/**
 * 基础模态对话框（D1.8 §1.5：surface-raised 圆角 12 + shadow-2，
 * 头部 56、内容 24、底部操作条 64）。支持遮罩点击、Esc、焦点陷阱与归还。
 */
export function Dialog({
  open,
  title,
  description,
  onClose,
  children,
  footer,
  size = "md",
  icon,
  iconTone = "info",
  initialFocusRef,
}: DialogProps) {
  const dialogRef = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const descriptionId = useId();

  useFocusTrap(open, dialogRef, { initialFocusRef, onEscape: onClose });

  if (!open) {
    return null;
  }

  return createPortal(
    <div
      className={styles.overlay}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={description ? descriptionId : undefined}
        tabIndex={-1}
        className={`${styles.dialog} ${styles[size]}`}
      >
        <header className={styles.header}>
          <div className={styles.headerLead}>
            {icon && (
              <span
                className={`${styles.icon} ${styles[iconTone]}`}
                aria-hidden="true"
              >
                {icon}
              </span>
            )}
            <div className={styles.heading}>
              <h2 id={titleId} className={styles.title}>
                {title}
              </h2>
              {description && (
                <p id={descriptionId} className={styles.description}>
                  {description}
                </p>
              )}
            </div>
          </div>
          <IconButton label={t("common.close")} size="sm" onClick={onClose}>
            <X size={16} aria-hidden="true" />
          </IconButton>
        </header>

        <div className={styles.body}>{children}</div>

        {footer && <footer className={styles.footer}>{footer}</footer>}
      </div>
    </div>,
    document.body,
  );
}
