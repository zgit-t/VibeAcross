import { Info, PanelLeftClose, PanelLeftOpen } from "lucide-react";
import { useApp } from "../../context/AppContext";
import { useI18n } from "../../i18n";
import { RESOURCE_NAV, SYSTEM_NAV, WORK_NAV } from "../../config/navigation";
import type { NavItem } from "../../config/navigation";
import { APP_NAME } from "../../config/app";
import logo from "../../assets/logo.png";
import { IconButton } from "../ui/IconButton";
import styles from "./StudioRail.module.css";

/**
 * Studio Rail：三组导航（工作 / 资源 / 系统），展开 200 / 折叠 56；
 * 折叠状态由 AppContext 持久化到 localStorage（≥1280 默认展开，<1280 默认折叠）。
 */
export function StudioRail() {
  const {
    activeView,
    navigate,
    sidebarCollapsed,
    toggleSidebar,
    openAbout,
  } = useApp();
  const { t } = useI18n();

  function renderItem(item: NavItem) {
    const active = activeView === item.id;
    const Icon = item.icon;
    const label = t(item.labelKey);
    return (
      <button
        key={item.id}
        type="button"
        className={`${styles.item} ${active ? styles.active : ""}`}
        aria-current={active ? "page" : undefined}
        aria-label={label}
        title={sidebarCollapsed ? label : undefined}
        onClick={() => navigate(item.id)}
      >
        <Icon
          size={18}
          strokeWidth={1.75}
          className={styles.itemIcon}
          aria-hidden="true"
        />
        <span className={styles.itemLabel}>{label}</span>
      </button>
    );
  }

  return (
    <aside
      className={`${styles.rail} ${sidebarCollapsed ? styles.collapsed : ""}`}
      data-collapsed={sidebarCollapsed ? "true" : "false"}
    >
      <div className={styles.brand}>
        <img
          className={styles.mark}
          src={logo}
          alt=""
          aria-hidden="true"
          draggable={false}
        />
        <span className={styles.brandText}>{APP_NAME}</span>
        <IconButton
          label={
            sidebarCollapsed ? t("nav.expandSidebar") : t("nav.collapseSidebar")
          }
          size="sm"
          className={styles.collapseButton}
          onClick={toggleSidebar}
        >
          {sidebarCollapsed ? (
            <PanelLeftOpen size={16} aria-hidden="true" />
          ) : (
            <PanelLeftClose size={16} aria-hidden="true" />
          )}
        </IconButton>
      </div>

      <nav className={styles.nav} aria-label={t("nav.primary")}>
        <div className={styles.group}>
          <div className={styles.groupLabel}>{t("nav.group.work")}</div>
          <div className={styles.divider} aria-hidden="true" />
          {WORK_NAV.map(renderItem)}
        </div>

        <div className={styles.group}>
          <div className={styles.groupLabel}>{t("nav.group.resources")}</div>
          <div className={styles.divider} aria-hidden="true" />
          {RESOURCE_NAV.map(renderItem)}
        </div>

        <div className={`${styles.group} ${styles.footer}`}>
          <div className={styles.groupLabel}>{t("nav.group.system")}</div>
          <div className={styles.divider} aria-hidden="true" />
          {SYSTEM_NAV.map(renderItem)}
          <button
            type="button"
            className={styles.item}
            aria-label={t("nav.about")}
            title={sidebarCollapsed ? t("nav.about") : undefined}
            onClick={openAbout}
          >
            <Info
              size={18}
              strokeWidth={1.75}
              className={styles.itemIcon}
              aria-hidden="true"
            />
            <span className={styles.itemLabel}>{t("nav.about")}</span>
          </button>
        </div>
      </nav>
    </aside>
  );
}
