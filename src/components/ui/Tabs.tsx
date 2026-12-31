import { useRef } from "react";
import type { KeyboardEvent, ReactNode } from "react";
import styles from "./Tabs.module.css";

export interface TabItem<T extends string> {
  value: T;
  label: string;
  icon?: ReactNode;
  count?: number;
  disabled?: boolean;
}

interface TabsProps<T extends string> {
  items: TabItem<T>[];
  value: T;
  onChange: (value: T) => void;
  ariaLabel: string;
  className?: string;
}

/**
 * 标签页切换（页内分组视图）：方向键 / Home / End 在可用标签间移动并切换，
 * 选中项带 2 px 信号色下划线。
 */
export function Tabs<T extends string>({
  items,
  value,
  onChange,
  ariaLabel,
  className,
}: TabsProps<T>) {
  const tabRefs = useRef(new Map<T, HTMLButtonElement>());

  const enabled = items.filter((item) => !item.disabled);
  const hasSelected = items.some((item) => item.value === value);
  const fallbackValue = enabled[0]?.value;

  function focusAndSelect(index: number) {
    const item = items[index];
    if (!item || item.disabled) {
      return;
    }
    onChange(item.value);
    tabRefs.current.get(item.value)?.focus();
  }

  function handleKeyDown(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    const lastIndex = items.length - 1;
    if (event.key === "ArrowRight") {
      event.preventDefault();
      for (let step = 1; step <= items.length; step += 1) {
        const next = items[(index + step) % items.length];
        if (!next.disabled) {
          focusAndSelect((index + step) % items.length);
          break;
        }
      }
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      for (let step = 1; step <= items.length; step += 1) {
        const nextIndex = (index - step + items.length) % items.length;
        if (!items[nextIndex].disabled) {
          focusAndSelect(nextIndex);
          break;
        }
      }
    } else if (event.key === "Home") {
      event.preventDefault();
      const firstEnabled = items.findIndex((item) => !item.disabled);
      if (firstEnabled >= 0) {
        focusAndSelect(firstEnabled);
      }
    } else if (event.key === "End") {
      event.preventDefault();
      for (let next = lastIndex; next >= 0; next -= 1) {
        if (!items[next].disabled) {
          focusAndSelect(next);
          break;
        }
      }
    }
  }

  return (
    <div
      className={[styles.tabs, className ?? ""].filter(Boolean).join(" ")}
      role="tablist"
      aria-label={ariaLabel}
    >
      {items.map((item, index) => {
        const selected = item.value === value;
        const focusable = selected || (!hasSelected && item.value === fallbackValue);
        return (
          <button
            key={item.value}
            ref={(element) => {
              if (element) {
                tabRefs.current.set(item.value, element);
              } else {
                tabRefs.current.delete(item.value);
              }
            }}
            type="button"
            role="tab"
            aria-selected={selected}
            tabIndex={focusable ? 0 : -1}
            disabled={item.disabled}
            className={`${styles.tab} ${selected ? styles.selected : ""}`}
            onClick={() => onChange(item.value)}
            onKeyDown={(event) => handleKeyDown(event, index)}
          >
            {item.icon && <span className={styles.icon}>{item.icon}</span>}
            <span>{item.label}</span>
            {typeof item.count === "number" && (
              <span className={styles.count}>{item.count}</span>
            )}
          </button>
        );
      })}
    </div>
  );
}
