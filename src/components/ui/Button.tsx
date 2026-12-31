import { LoaderCircle } from "lucide-react";
import { forwardRef } from "react";
import type { ButtonHTMLAttributes, ReactNode } from "react";
import styles from "./Button.module.css";

export type ButtonVariant =
  | "primary"
  | "secondary"
  | "ghost"
  | "text"
  | "danger";
export type ButtonSize = "sm" | "md";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: ReactNode;
  iconRight?: ReactNode;
  /** loading 时保留宽度显示 spinner，并禁用交互。 */
  loading?: boolean;
  fullWidth?: boolean;
}

/**
 * 通用按钮（D1.8 §1.5）：主 36 / 窄 32，圆角 8；默认 type="button"，
 * 避免在表单中意外触发提交。
 */
export const Button = forwardRef<HTMLButtonElement, ButtonProps>(function Button(
  {
    variant = "secondary",
    size = "md",
    icon,
    iconRight,
    loading = false,
    fullWidth = false,
    className,
    children,
    type = "button",
    disabled,
    onClick,
    ...rest
  },
  ref,
) {
  const classes = [
    styles.button,
    styles[variant],
    styles[size],
    fullWidth ? styles.fullWidth : "",
    className ?? "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <button
      ref={ref}
      type={type}
      className={classes}
      disabled={disabled || loading}
      data-loading={loading ? "true" : undefined}
      aria-busy={loading || undefined}
      onClick={loading ? undefined : onClick}
      {...rest}
    >
      {loading ? (
        <LoaderCircle
          className={styles.spinner}
          size={14}
          strokeWidth={2}
          aria-hidden="true"
        />
      ) : (
        icon && <span className={styles.icon}>{icon}</span>
      )}
      {children && <span>{children}</span>}
      {iconRight && !loading && <span className={styles.icon}>{iconRight}</span>}
    </button>
  );
});
