import { useId } from "react";
import type { SelectHTMLAttributes } from "react";
import { Select } from "./Select";
import type { SelectOption } from "./Select";
import styles from "./Field.module.css";

export type { SelectOption };

interface SelectFieldProps
  extends Omit<SelectHTMLAttributes<HTMLSelectElement>, "id" | "children"> {
  label: string;
  options: SelectOption[];
  error?: string;
  hint?: string;
  required?: boolean;
}

/** 带标签、提示与错误信息的下拉选择项（基于 Select）。 */
export function SelectField({
  label,
  options,
  error,
  hint,
  required,
  className,
  ...rest
}: SelectFieldProps) {
  const id = useId();
  const hintId = hint ? `${id}-hint` : undefined;
  const errorId = error ? `${id}-error` : undefined;

  return (
    <div className={styles.field}>
      <label htmlFor={id} className={styles.label}>
        {label}
        {required && <span className={styles.required}> *</span>}
      </label>
      <Select
        id={id}
        options={options}
        invalid={Boolean(error)}
        className={className}
        aria-describedby={[hintId, errorId].filter(Boolean).join(" ") || undefined}
        {...rest}
      />
      {hint && !error && (
        <p id={hintId} className={styles.hint}>
          {hint}
        </p>
      )}
      {error && (
        <p id={errorId} className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
