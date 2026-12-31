import { useEffect, useState } from "react";
import { useRoute } from "../../context/navigation";
import { PageActionProvider } from "../../context/PageActionContext";
import { useI18n } from "../../i18n";
import { AboutDialog } from "../AboutDialog";
import { UpdateReadyDialog } from "../../features/update/UpdateReadyDialog";
import { CommandBar } from "./CommandBar";
import { StudioRail } from "./StudioRail";
import { CommandPalette } from "../../features/search/CommandPalette";
import { OverviewPage } from "../../pages/OverviewPage";
import { ProjectsPage } from "../../pages/ProjectsPage";
import { ToolsPage } from "../../pages/ToolsPage";
import { TutorialsPage } from "../../pages/TutorialsPage";
import { TasksPage } from "../../pages/TasksPage";
import { SessionsPage } from "../../pages/SessionsPage";
import { SettingsPage } from "../../pages/SettingsPage";
import type { ViewId } from "../../types/navigation";
import styles from "./AppShell.module.css";

function renderView(view: ViewId) {
  switch (view) {
    case "projects":
      return <ProjectsPage />;
    case "sessions":
      return <SessionsPage />;
    case "tasks":
      return <TasksPage />;
    case "tools":
      return <ToolsPage />;
    case "tutorials":
      return <TutorialsPage />;
    case "settings":
      return <SettingsPage />;
    case "home":
    default:
      return <OverviewPage />;
  }
}

/**
 * 应用外壳：Studio Rail + Command Bar + 内容区 + 命令面板 + 全局弹窗。
 * 路由由导航 store（view + params，sessionStorage 持久化）驱动。
 */
export function AppShell() {
  const route = useRoute();
  const { t } = useI18n();
  const [paletteOpen, setPaletteOpen] = useState(false);

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (
        (event.ctrlKey || event.metaKey) &&
        event.key.toLowerCase() === "k"
      ) {
        event.preventDefault();
        setPaletteOpen((prev) => !prev);
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, []);

  return (
    <PageActionProvider>
      <a className={styles.skipLink} href="#main-content">
        {t("nav.skipToContent")}
      </a>
      <div className={styles.shell}>
        <StudioRail />
        <div className={styles.body}>
          <CommandBar onOpenPalette={() => setPaletteOpen(true)} />
          <main id="main-content" className={styles.main} tabIndex={-1}>
            <div className={styles.content}>{renderView(route.view)}</div>
          </main>
        </div>
        <CommandPalette
          open={paletteOpen}
          onClose={() => setPaletteOpen(false)}
        />
        <AboutDialog />
        <UpdateReadyDialog />
      </div>
    </PageActionProvider>
  );
}
