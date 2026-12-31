import { Search } from "lucide-react";
import { useI18n } from "../../i18n";
import type { TranslationKey } from "../../i18n";
import { useRoute } from "../../context/navigation";
import { usePageActions } from "../../context/PageActionContext";
import type { ViewId } from "../../types/navigation";
import styles from "./CommandBar.module.css";

const GROUP_KEY: Record<ViewId, TranslationKey> = {
  home: "nav.group.work",
  projects: "nav.group.work",
  sessions: "nav.group.work",
  tasks: "nav.group.work",
  tools: "nav.group.resources",
  tutorials: "nav.group.resources",
  settings: "nav.group.system",
};

const PAGE_KEY: Record<ViewId, TranslationKey> = {
  home: "nav.home",
  projects: "nav.projects",
  sessions: "nav.sessions",
  tasks: "nav.tasks",
  tools: "nav.tools",
  tutorials: "nav.tutorials",
  settings: "nav.settings",
};

interface CommandBarProps {
  onOpenPalette: () => void;
}

/**
 * 顶部命令栏（D1.3 §1 / D1.5 §1）：高 52，面包屑 + 命令面板触发器 +
 * 当前页面动作槽（最多 1 个主按钮 + 1 个次要图标按钮）。
 */
export function CommandBar({ onOpenPalette }: CommandBarProps) {
  const { t } = useI18n();
  const route = useRoute();
  const actions = usePageActions();

  return (
    <header className={styles.bar}>
      <nav
        className={styles.breadcrumb}
        aria-label={t("commandBar.breadcrumbAria")}
      >
        <span className={styles.crumbGroup}>{t(GROUP_KEY[route.view])}</span>
        <span className={styles.crumbSeparator} aria-hidden="true">
          /
        </span>
        <span className={styles.crumbPage} aria-current="page">
          {t(PAGE_KEY[route.view])}
        </span>
      </nav>

      <button
        type="button"
        className={styles.trigger}
        aria-label={t("commandBar.searchAria")}
        aria-haspopup="dialog"
        aria-keyshortcuts="Control+K Meta+K"
        onClick={onOpenPalette}
      >
        <Search className={styles.triggerIcon} size={16} aria-hidden="true" />
        <span className={styles.triggerLabel}>
          {t("commandBar.searchTrigger")}
        </span>
        <kbd className={styles.kbd}>Ctrl K</kbd>
      </button>

      <div className={styles.actions}>
        {actions.secondary && (
          <div className={styles.secondary}>{actions.secondary}</div>
        )}
        {actions.primary && (
          <div className={styles.primary}>{actions.primary}</div>
        )}
      </div>
    </header>
  );
}
