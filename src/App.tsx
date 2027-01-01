import { AppProvider } from "./context/AppContext";
import { ThemeProvider } from "./context/ThemeProvider";
import { I18nProvider } from "./i18n";
import { RevisionProvider } from "./context/RevisionContext";
import { SnapshotProvider } from "./context/SnapshotContext";
import { ProjectsProvider } from "./context/ProjectsContext";
import { ToolsProvider } from "./context/ToolsContext";
import { WorkspaceProvider } from "./context/WorkspaceContext";
import { ToastProvider } from "./components/ui/Toast";
import { AppShell } from "./components/layout/AppShell";

export function App() {
  return (
    <ThemeProvider>
      <AppProvider>
        <I18nProvider>
          <RevisionProvider>
            <SnapshotProvider>
              <ProjectsProvider>
                <ToolsProvider>
                  <WorkspaceProvider>
                    <ToastProvider>
                      <AppShell />
                    </ToastProvider>
                  </WorkspaceProvider>
                </ToolsProvider>
              </ProjectsProvider>
            </SnapshotProvider>
          </RevisionProvider>
        </I18nProvider>
      </AppProvider>
    </ThemeProvider>
  );
}
