import { ChevronDown } from "lucide-react";
import type { SelectHTMLAttributes } from "react";
import styles from "./Select.module.css";

export interface SelectOption {
  value: string;
  label: string;
}

export interface SelectProps
  extends Omit<SelectHTMLAttributes<HTMLSelectElement>, "children"> {
  options: SelectOption[];
  /** 校验失败：danger 描边 + aria-invalid。 */
  invalid?: boolean;
}

/**
 * 无标签基础下拉（D1.8 §1.5）：同输入框，右侧 chevron 16；
 * 带标签表单请使用 SelectField。
 */
export function Select({
  options,
  invalid = false,
  className,
  "aria-invalid": ariaInvalid,
  ...rest
}: SelectProps) {
  return (
    <span className={styles.wrapper}>
      <select
        className={[styles.select, invalid ? styles.invalid : "", className ?? ""]
          .filter(Boolean)
          .join(" ")}
        aria-invalid={invalid ? true : ariaInvalid}
        {...rest}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
      <ChevronDown className={styles.chevron} size={16} aria-hidden="true" />
    </span>
  );
}
