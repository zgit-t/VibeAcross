import { Info, TriangleAlert } from "lucide-react";
import { useRef } from "react";
import type { ReactNode } from "react";
import { t } from "../../i18n/translate";
import { Button } from "./Button";
import { Dialog } from "./Dialog";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  tone?: "primary" | "danger";
  busy?: boolean;
  /** 额外禁用确认按钮（如目标不可用时），与 `busy` 叠加生效。 */
  confirmDisabled?: boolean;
  onConfirm: () => void;
  onClose: () => void;
  children?: ReactNode;
}

/**
 * 通用确认对话框（D1.8 §1.5）：顶部语义图标、正文含对象与后果，
 * 初始焦点在「取消」，危险操作主按钮为 danger 实心。
 */
export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = t("common.confirm"),
  cancelLabel = t("common.cancel"),
  tone = "primary",
  busy = false,
  confirmDisabled = false,
  onConfirm,
  onClose,
  children,
}: ConfirmDialogProps) {
  const cancelRef = useRef<HTMLButtonElement>(null);
  const danger = tone === "danger";

  return (
    <Dialog
      open={open}
      title={title}
      description={description}
      size="sm"
      icon={
        danger ? (
          <TriangleAlert size={18} aria-hidden="true" />
        ) : (
          <Info size={18} aria-hidden="true" />
        )
      }
      iconTone={danger ? "danger" : "info"}
      initialFocusRef={cancelRef}
      onClose={busy ? () => undefined : onClose}
      footer={
        <>
          <Button
            ref={cancelRef}
            variant="secondary"
            onClick={onClose}
            disabled={busy}
          >
            {cancelLabel}
          </Button>
          <Button
            variant={danger ? "danger" : "primary"}
            onClick={onConfirm}
            disabled={busy || confirmDisabled}
            loading={busy}
          >
            {busy ? t("common.processing") : confirmLabel}
          </Button>
        </>
      }
    >
      {children}
    </Dialog>
  );
}
