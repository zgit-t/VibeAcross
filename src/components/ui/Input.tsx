import { forwardRef } from "react";
import type { InputHTMLAttributes } from "react";
import styles from "./Input.module.css";

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  /** 校验失败：danger 描边 + aria-invalid。 */
  invalid?: boolean;
}

/**
 * 无标签基础输入框（D1.8 §1.5）：高 36、surface-sunken 底、
 * 圆角 6；带标签表单请使用 TextField。
 */
export const Input = forwardRef<HTMLInputElement, InputProps>(function Input(
  { invalid = false, className, "aria-invalid": ariaInvalid, ...rest },
  ref,
) {
  return (
    <input
      ref={ref}
      className={[styles.input, invalid ? styles.invalid : "", className ?? ""]
        .filter(Boolean)
        .join(" ")}
      aria-invalid={invalid ? true : ariaInvalid}
      {...rest}
    />
  );
});
