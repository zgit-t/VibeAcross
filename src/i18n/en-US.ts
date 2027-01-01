import type { zhCN } from "./zh-CN";

/**
 * English dictionary.
 *
 * Typed as a complete map of the Simplified Chinese base keys, so a missing or
 * misspelled key is a compile-time error.
 */
export const enUS: Record<keyof typeof zhCN, string> = {
  // App info
  "app.description":
    "VibeAcross brings your local projects, AI coding tools and development tasks together, all stored on your own machine.",

  // Common actions & states
  "common.confirm": "Confirm",
  "common.cancel": "Cancel",
  "common.close": "Close",
  "common.save": "Save",
  "common.saving": "Saving…",
  "common.create": "Create",
  "common.import": "Import",
  "common.delete": "Delete",
  "common.remove": "Remove",
  "common.edit": "Edit",
  "common.retry": "Retry",
  "common.browse": "Browse…",
  "common.clear": "Clear",
  "common.loading": "Loading…",
  "common.gotIt": "Got it",
  "common.processing": "Working…",
  "common.detecting": "Detecting…",
  "common.sending": "Sending…",
  "common.clearFilter": "Clear filters",
  "common.all": "All",
  "common.reading": "Reading…",
  "common.notSet": "Not set",

  // Formatting fallbacks
  "format.never": "Never",
  "format.unknown": "Unknown",
  "format.notRecorded": "Not recorded",

  // Error fallbacks
  "error.genericDefault": "Something went wrong. Please try again.",
  "error.notDesktop": "Not running in the desktop app; local data is unavailable.",
  "error.readProjects": "Failed to load projects.",
  "error.readTools": "Failed to load tools.",
  "error.readTasks": "Failed to load tasks.",
  "error.readWorkspace": "Failed to load sessions.",
  "error.readSessions": "Failed to load sessions.",
  "error.readSnapshot": "Failed to load the workspace overview.",
  "error.saveSettings": "Failed to save settings.",

  // Navigation & shell
  "nav.home": "Home",
  "nav.overview": "Overview",
  "nav.projects": "Projects",
  "nav.tools": "Tools",
  "nav.tutorials": "Tutorials",
  "nav.tasks": "Tasks",
  "nav.sessions": "Sessions",
  "nav.settings": "Settings",
  "nav.about": "About",
  "nav.primary": "Primary navigation",
  "nav.collapseSidebar": "Collapse sidebar",
  "nav.expandSidebar": "Expand sidebar",
  "nav.skipToContent": "Skip to main content",
  "nav.group.work": "Work",
  "nav.group.resources": "Resources",
  "nav.group.system": "System",

  // Command bar & command palette
  "commandBar.breadcrumbAria": "Current location",
  "commandBar.searchTrigger": "Search or run a command…",
  "commandBar.searchAria": "Open command palette",
  "palette.title": "Command palette",
  "palette.placeholder": "Search pages, items, or run a command…",
  "palette.navigation": "Navigation",
  "palette.theme": "Theme",
  "palette.pageActions": "Page actions",
  "palette.groupProjects": "Projects",
  "palette.groupTasks": "Tasks",
  "palette.groupSessions": "Work contexts",
  "palette.groupTools": "Tools",
  "palette.groupTutorials": "Tutorials",
  "palette.searching": "Searching…",
  "palette.desktopOnly": "Object search is only available in the desktop app.",
  "palette.currentTheme": "Current",

  // UI control defaults
  "ui.search": "Search",
  "ui.searchPlaceholder": "Search…",
  "ui.clearSearch": "Clear search",

  // Native dialogs
  "dialog.pickDirectory": "Select folder",
  "dialog.pickExecutable": "Select executable",
  "dialog.executableFilter": "Executable files",

  // About dialog
  "about.title": "About {name}",
  "about.version": "Version {version}",
  "about.tagline": "AI coding tools & project session manager",
  "about.featuresTitle": "Key features",
  "about.feature.projects.title": "Project management",
  "about.feature.projects.desc":
    "Keep your local projects in one place to find, open, and switch between them easily.",
  "about.feature.tools.title": "AI coding tool switching",
  "about.feature.tools.desc":
    "Choose a suitable AI coding tool for each project to reduce the cost of switching between tools.",
  "about.feature.sessions.title": "Session management",
  "about.feature.sessions.desc":
    "Browse a project's past sessions, and create new ones or resume existing ones based on what the tool actually supports.",
  "about.feature.linking.title": "Project–session linking",
  "about.feature.linking.desc":
    "Organize sessions by project and AI coding tool so it is clearer which context belongs to which work.",
  "about.toolsTitle": "Supported AI coding tools",
  "about.toolsEmpty":
    "Open the desktop app to see the AI coding tools supported and detected on this machine.",
  "about.repository": "Open source repository",
  "about.viewSource": "View source",
  "about.openSourceFailed": "Could not open the link. Visit it manually: {url}",

  // Backend greeting demo
  "greeting.title": "Backend communication demo",
  "greeting.hintBefore": "Enter a name and send; the request is handled by the Rust",
  "greeting.hintCode": "greet",
  "greeting.hintAfter": "command.",
  "greeting.placeholder": "Enter your name",
  "greeting.send": "Send to Rust",
  "greeting.sending": "Sending…",
  "greeting.offline": "Not connected to the desktop backend. Run inside the Tauri window.",
  "greeting.failure": "Call failed: {message}",
  "greeting.emptyName": "Enter a name before sending a request to the Rust backend.",
  "greeting.browserNoBackend": "Running in browser preview mode; no connection to the Rust backend.",

  // Overview page
  "overview.title": "Overview",
  "overview.description": "Your development workspace at a glance.",
  "overview.autoRestore.running": "Auto-restoring",
  "overview.autoRestore.success": "Auto-restored",
  "overview.autoRestore.failed": "Auto-restore failed",
  "overview.autoRestore.defaultMessage": "Auto-restoring your last work context…",
  "overview.resume.title": "Resume Work",
  "overview.resume.description": "Restore your most recent workspace (project + tool).",
  "overview.resume.allSessions": "All Sessions",
  "overview.resume.projectDeleted": "Project deleted",
  "overview.resume.noTool": "No tool specified",
  "overview.resume.task": "Task: {title}",
  "overview.resume.lastUsed": "Last used {time}",
  "overview.resume.lastFailed": "Last restore failed: {reason}",
  "overview.resume.restoring": "Restoring…",
  "overview.resume.restore": "Restore",
  "overview.resume.emptyTitle": "No work context yet",
  "overview.resume.emptyDescription":
    "Save a project + tool + task combination on the Sessions page to restore it in one click.",
  "overview.resume.goSessions": "Go to Sessions",
  "overview.resume.error": "Failed to restore the workspace.",
  "overview.recentProjects.title": "Recent Projects",
  "overview.recentProjects.description": "Recently opened local projects.",
  "overview.recentProjects.allProjects": "All Projects",
  "overview.recentProjects.addProject": "Add Project",
  "overview.recentProjects.emptyTitle": "No projects yet",
  "overview.recentProjects.emptyDescription":
    "Create a new project folder, or import an existing local folder.",
  "overview.recentSessions.title": "Recent sessions",
  "overview.recentSessions.description":
    "Your most recently used AI tool sessions.",
  "overview.recentSessions.goProjects": "Browse projects",
  "overview.recentSessions.emptyTitle": "No sessions yet",
  "overview.recentSessions.emptyDescription":
    "Start an AI tool session in a project and recent sessions will appear here.",
  "overview.recentSessions.lastUsed": "Last used {time}",
  "overview.recentSessions.open": "Open session",
  "overview.recentSessions.toolUnavailable": "Tool unavailable",
  "overview.recentSessions.projectGone": "Project removed",
  "overview.recentSessions.dialogTitle": "Open session",
  "overview.recentSessions.dialogDescription":
    "Open the selected history session directly in its tool.",
  "overview.recentSessions.fieldSession": "Session",
  "overview.recentSessions.fieldProject": "Project",
  "overview.recentSessions.fieldTool": "Tool",
  "overview.recentSessions.confirm": "Open session",
  "overview.recentSessions.opened": "Opened session “{name}”",
  "overview.recentSessions.openFailed": "Failed to open the session.",
  "overview.recentSessions.reasonProjectGone":
    "This session's project was removed, so it can't be opened.",
  "overview.recentSessions.reasonPathMissing":
    "The project folder is missing or inaccessible, so this session can't be opened.",
  "overview.recentSessions.reasonNativeDeleted":
    "The native session has been deleted and can't be restored.",
  "overview.recentSessions.reasonNoNativeId":
    "This session has no native session id, so it can't be opened directly.",
  "overview.recentSessions.reasonToolUnavailable":
    "This session's tool is currently unavailable, so it can't be opened.",
  "overview.recentSessions.reasonUnsupported":
    "This tool doesn't support opening history sessions directly.",
  "overview.recentSessions.reasonChecking":
    "Checking whether this session can be opened…",
  "overview.tasks.title": "Tasks",
  "overview.tasks.description": "Task status at a glance.",
  "overview.tasks.allTasks": "All Tasks",
  "overview.tasks.emptyTitle": "No tasks yet",
  "overview.tasks.emptyDescription": "Create tasks to track your progress.",
  "overview.tasks.goTasks": "Go to Tasks",
  "overview.tools.title": "Development Tools",
  "overview.tools.description": "An overview of detected tools.",
  "overview.tools.manage": "Manage",
  "overview.tools.defaultSuffix": " · Default",
  "overview.tools.emptyTitle": "No tools detected yet",
  "overview.tools.emptyDescription":
    "Go to the Tools page to detect installed AI coding tools, or add one manually.",
  "overview.tools.goTools": "Go to Tools",

  // Projects page
  "projects.title": "Projects",
  "projects.description": "Manage your local projects. Data is stored in a local SQLite database.",
  "projects.add": "Add Project",
  "projects.sortAria": "Project sort order",
  "projects.sort.recent": "Recently opened",
  "projects.sort.created": "Date created",
  "projects.sort.name": "Name",
  "projects.notDesktopTitle": "No local data connection",
  "projects.notDesktopBody": "Not running in the desktop app; project data is unavailable.",
  "projects.loadFailedTitle": "Failed to load",
  "projects.searchPlaceholder": "Search project name or path…",
  "projects.searchLabel": "Search projects",
  "projects.favoritesOnly": "Favorites only",
  "projects.count": "{filtered} / {total} projects",
  "projects.loading": "Loading projects…",
  "projects.emptyTitle": "No projects yet",
  "projects.emptyDescription": "Create a new project folder, or import an existing local folder.",
  "projects.noMatchTitle": "No matching projects",
  "projects.noMatchDescription": "Try adjusting your search or filters.",
  "projects.notFound": "Project not found. It may have been removed.",
  "projects.removeFailed": "Failed to remove the project.",
  "projects.favoriteFailed": "Failed to update the favorite status.",
  "projects.setToolFailed": "Failed to set the current tool.",
  "projects.launchedTitle": "Launched the {tool} process",
  "projects.launchedMessage": "Working directory: {dir}",
  "projects.launchFailedTitle": "Failed to launch the tool",

  // Remove project (shared by list and detail)
  "removeProject.title": "Remove project",
  "removeProject.description":
    "Choose how to handle this project. The default only removes the record and never deletes files on disk.",
  "removeProject.scopeAria": "Removal scope",
  "removeProject.optionRecord": "Remove from VibeAcross only",
  "removeProject.optionRecordDescription":
    "Removes the project record from the list. The folder and its files on disk stay untouched.",
  "removeProject.optionRecordNote":
    "Recommended. You can import the folder again at any time.",
  "removeProject.optionFolder": "Also delete the folder on disk",
  "removeProject.optionFolderDescription":
    "Deletes the project folder and everything inside it on disk.",
  "removeProject.optionFolderNote":
    "This permanently deletes files and cannot be undone.",
  "removeProject.folderConfirmTitle": "Delete the folder on disk?",
  "removeProject.folderConfirmDescription":
    "This permanently deletes the disk folder for 「{name}」 and everything inside it. This cannot be undone.",
  "removeProject.folderWarning":
    "The following folder and all of its files and subfolders will be permanently deleted:",
  "removeProject.nameLabel": "Project",
  "removeProject.pathLabel": "Path",
  "removeProject.folderConfirmHint":
    "The project record is removed from VibeAcross only after the folder is deleted. If deletion fails, the record is kept so you can retry.",
  "removeProject.folderConfirmLabel": "Delete folder and remove",
  "removeProject.nativeNote":
    "Note: native sessions already stored by AI tools (such as Claude Code or OpenCode) are not deleted and remain in the tool. If a project with the same name is later re-created at the same path, VibeAcross treats it as a new project and will not automatically re-associate those past sessions.",

  // Project list
  "projectList.noTool": "No tool selected",
  "projectList.defaultNotDetected": "(not detected yet)",
  "projectList.defaultNotLaunchable": "(currently cannot launch)",
  "projectList.defaultRemoved": "(tool removed)",
  "projectList.pathMissing": "Path missing",
  "projectList.launchNoDir": "Project folder unavailable; cannot launch",
  "projectList.launchPickTool": "Select an available development tool first",
  "projectList.launchNotDetected":
    "The current tool has not been detected yet; detect or reselect it",
  "projectList.launchNotLaunchable":
    "The current tool cannot be launched; check its configuration",
  "projectList.launchToolRemoved": "The current tool was removed; select another",
  "projectList.launch": "Launch 「{name}」",
  "projectList.favorite": "Favorited",
  "projectList.viewDetailAria": "View project details: {name}",
  "projectList.lastOpened": "Last opened: {time}",
  "projectList.selectToolAria": "Select the current tool for 「{name}」",
  "projectList.noLaunchableTool": "No launchable tool yet; detect or add one in Tools first",
  "projectList.selectDefaultTool": "Select this project's current tool",
  "projectList.moreActions": "More actions: {name}",
  "projectList.viewDetail": "View details",
  "projectList.rename": "Rename",
  "projectList.unfavorite": "Remove from favorites",
  "projectList.favoriteAction": "Favorite",
  "projectList.removeProject": "Remove project",
  "projectList.cannotRemove": "Cannot remove",

  // Add project dialog
  "addProject.title": "Add project",
  "addProject.description": "Create a new project folder, or import an existing local folder.",
  "addProject.modeAria": "Add project mode",
  "addProject.modeCreate": "Create new project",
  "addProject.modeImport": "Import existing folder",
  "addProject.nameLabel": "Project name",
  "addProject.namePlaceholder": "e.g. my-project",
  "addProject.locationLabel": "Location",
  "addProject.locationPlaceholder": "Select an existing folder",
  "addProject.locationHint": "The new project folder will be created inside it.",
  "addProject.targetPreview": "Will create:",
  "addProject.importPathLabel": "Folder path",
  "addProject.importPathPlaceholder": "Select a local folder to import",
  "addProject.importNameLabel": "Project name (optional)",
  "addProject.importNamePlaceholder": "Leave blank to use the folder name",
  "addProject.errName": "Enter a project name.",
  "addProject.errLocation": "Select the folder for the project.",
  "addProject.errPath": "Select the folder to import.",
  "addProject.failed": "Failed to add the project.",
  "projectDetail.title": "Project details",
  "projectDetail.back": "Back to projects",
  "projectDetail.openFolder": "Open folder",
  "projectDetail.notFoundTitle": "Project not found",
  "projectDetail.notFoundDescription": "This project may have been removed.",
  "projectDetail.dirUnavailableTitle": "Folder unavailable",
  "projectDetail.dirUnavailableBody":
    "The project folder no longer exists and may have been moved or deleted. Recover it on disk, then use Relocate.",
  "projectDetail.nameLabel": "Name",
  "projectDetail.nameAria": "Project name",
  "projectDetail.notesLabel": "Notes",
  "projectDetail.notesPlaceholder": "Add notes to help identify this project…",
  "projectDetail.notesAria": "Project notes",
  "projectDetail.saveNotes": "Save notes",
  "projectDetail.pathLabel": "Path",
  "projectDetail.relocate": "Relocate…",
  "projectDetail.favoriteLabel": "Favorite",
  "projectDetail.favorited": "Favorited",
  "projectDetail.addFavorite": "Add to favorites",
  "projectDetail.toolRemoved": "(removed tool)",
  "projectDetail.launch": "Launch tool",
  "projectDetail.infoLabel": "Info",
  "projectDetail.createdAt": "Created",
  "projectDetail.updatedAt": "Updated",
  "projectDetail.lastOpened": "Last opened",
  "projectDetail.dangerLabel": "Danger zone",
  "projectDetail.dangerHint":
    "When removing, you can choose to remove only the record, or also delete the folder on disk.",
  "projectDetail.removeProject": "Remove project",
  "projectDetail.nameEmpty": "Project name cannot be empty.",
  "projectDetail.actionFailed": "Action failed.",
  "projectDetail.launchFailed": "Failed to launch the tool.",
  "projectDetail.launched": "Launched the {tool} process (PID {pid}).",

  // Project health check
  "health.sectionTitle": "Project health",
  "health.recheck": "Recheck",
  "health.rechecking": "Checking…",
  "health.pathLabel": "Folder",
  "health.toolLabel": "Default tool",
  "health.pathOk": "OK",
  "health.pathMissing": "Folder missing",
  "health.pathNotDirectory": "Not a folder",
  "health.pathInaccessible": "No access",
  "health.pathUnknown": "Unknown",
  "health.toolNotConfigured": "Not set",
  "health.toolMissing": "Not found",
  "health.toolUnavailable": "Unavailable",
  "health.toolNotLaunchable": "Cannot launch safely",
  "health.toolReady": "Ready",
  "health.pathHint": "The folder is unavailable; relocate it to the correct location.",
  "health.goTools": "Fix in Tools",
  "health.openDir": "Open folder",
  "health.openDirUnavailable": "Folder unavailable; cannot open",
  "health.copyPath": "Copy path",
  "health.copied": "Path copied",
  "health.copyFailed": "Failed to copy the path; please copy it manually.",
  "health.openFailed": "Could not open the project folder.",
  "health.recheckFailed": "Health check failed.",
  "health.relocateConfirmTitle": "Relocate project?",
  "health.relocateConfirmDescription":
    "Update the location of 「{name}」 to {path}. This does not move, copy, or delete any source code.",
  "health.relocateConfirmAction": "Update location",

  // Project tasks section
  "projectTasks.label": "Tasks",
  "projectTasks.labelCount": "Tasks ({count})",
  "projectTasks.newTask": "New task",
  "projectTasks.emptyTitle": "This project has no tasks yet",
  "projectTasks.emptyDescription": "Create tasks to track this project's development plan.",

  // Tasks page
  "tasks.title": "Tasks",
  "tasks.description": "Track the progress, priority and due date of development tasks.",
  "tasks.new": "New Task",
  "tasks.notDesktopTitle": "Desktop runtime unavailable",
  "tasks.notDesktopBody": "Tasks are stored in local SQLite and only available in the desktop app.",
  "tasks.needProjectTitle": "Create a project first",
  "tasks.needProjectBody":
    "Tasks belong to a project. Create or import a project on the Projects page, then add tasks.",
  "tasks.searchPlaceholder": "Search task title or description…",
  "tasks.searchLabel": "Search tasks",
  "tasks.filterProjectAria": "Filter by project",
  "tasks.allProjects": "All projects",
  "tasks.filterPriorityAria": "Filter by priority",
  "tasks.allPriorities": "All priorities",
  "tasks.priorityOption": "Priority {label}",
  "tasks.count": "{count} tasks",
  "tasks.countLoading": "{count} tasks (loading…)",
  "tasks.filterStatusAria": "Filter by status",
  "tasks.sortAria": "Sort order",
  "tasks.allStatus": "All statuses",
  "tasks.noMatchTitle": "No matching tasks",
  "tasks.noMatchDescription": "Try adjusting your search or filters.",
  "tasks.emptyTitle": "No tasks yet",
  "tasks.emptyDescription": "Create tasks to track your development plan.",

  // Task dialog
  "taskDialog.titleEdit": "Edit task",
  "taskDialog.titleCreate": "New task",
  "taskDialog.descriptionEdit": "Update the task content, status and priority.",
  "taskDialog.descriptionCreate": "Create a new development task.",
  "taskDialog.titleLabel": "Task title",
  "taskDialog.titlePlaceholder": "e.g. Fix login endpoint error handling",
  "taskDialog.projectLabel": "Project",
  "taskDialog.statusLabel": "Status",
  "taskDialog.priorityLabel": "Priority",
  "taskDialog.dueLabel": "Due date",
  "taskDialog.dueHint": "Optional. Leave blank for no due date.",
  "taskDialog.descriptionLabel": "Description",
  "taskDialog.descriptionPlaceholder": "Add background or acceptance criteria…",
  "taskDialog.errTitle": "Enter a task title.",
  "taskDialog.errProject": "Select a project.",
  "taskDialog.errDue": "Invalid due date.",
  "taskDialog.failed": "Failed to save the task.",
  "taskDialog.needProjectTitle": "Create a project first",
  "taskDialog.needProjectBody":
    "A task must belong to a project. Create or import a project on the Projects page first.",

  // Task list
  "taskList.reopen": "Reopen task",
  "taskList.complete": "Mark as done",
  "taskList.unknownProject": "Unknown project",
  "taskList.due": "Due {date}",
  "taskList.overdue": " (overdue)",
  "taskList.priority": "Priority {label}",
  "taskList.updatedAt": "Updated: {time}",
  "taskList.edit": "Edit task",
  "taskList.delete": "Delete task",
  "taskList.confirmDeleteTitle": "Delete task?",
  "taskList.confirmDeleteDescription": "This permanently deletes 「{title}」 and cannot be undone.",
  "taskList.statusFailed": "Failed to update the task status.",
  "taskList.deleteFailed": "Failed to delete the task.",

  // Task status / priority / sort
  "taskStatus.todo": "To do",
  "taskStatus.inProgress": "In progress",
  "taskStatus.done": "Done",
  "taskPriority.low": "Low",
  "taskPriority.medium": "Medium",
  "taskPriority.high": "High",
  "taskSort.updated": "Recently updated",
  "taskSort.created": "Date created",

  // Tools page
  "tools.title": "Tools",
  "tools.description": "Detect and manage AI coding tools installed on this machine.",
  "tools.redetect": "Detect again",
  "tools.add": "Add Tool",
  "tools.notice": "Detection runs entirely on this machine; nothing is uploaded and nothing is downloaded or installed.",
  "tools.lastDetection": " Last full detection: {time}.",
  "tools.unavailableTitle": "Unavailable",
  "tools.unavailableBody": "Not running in the desktop app; installed-tool info is unavailable.",
  "tools.errorTitle": "Action failed",
  "tools.searchPlaceholder": "Search tool name, vendor or path…",
  "tools.searchLabel": "Search tools",
  "tools.filterAria": "Filter by detection status",
  "tools.count": "{filtered} / {total} tools · {detected} detected",
  "tools.loading": "Loading tools…",
  "tools.emptyTitle": "No tool information",
  "tools.emptyDescription": "Run in the desktop app to detect tools installed on this machine.",
  "tools.noMatchTitle": "No matching tools",
  "tools.noMatchDescription": "Try adjusting your search or filters.",
  "tools.default": "Default",
  "tools.custom": "Custom",
  "tools.auto": "Auto-detected",
  "tools.manual": "Manual",
  "tools.version": "Version {version}",
  "tools.detectedAt": "Detected {time}",
  "tools.manualConfig": "Configure manually",
  "tools.detect": "Detect",
  "tools.revalidate": "Revalidate",
  "tools.unsetDefault": "Unset default",
  "tools.setDefault": "Set as default",
  "tools.configure": "Configure",
  "tools.tutorial": "Guide",
  "tools.remove": "Remove",
  "tools.confirmRemoveTitle": "Remove tool config",
  "tools.confirmRemoveDescription":
    "This removes the local configuration record for 「{name}」 from the list. It does not uninstall or delete any files.",
  "tools.confirmRemoveNote":
    "You can add it again at any time via Detect again or Configure manually.",

  // Tool status / type / launch capability
  "toolStatus.detected": "Detected",
  "toolStatus.notDetected": "Not detected yet",
  "toolStatus.notInstalled": "Not installed",
  "toolStatus.pathMissing": "Path invalid",
  "toolStatus.unverified": "Unverified",
  "toolStatus.detectionFailed": "Detection failed",
  "toolType.desktop": "Desktop app",
  "toolType.cli": "Command-line tool",
  "launchSupport.supported": "Launchable",
  "launchSupport.needsConfiguration": "Needs configuration",
  "launchSupport.unsupported": "Launch not supported",
  "launchSupport.unavailable": "Unavailable",
  "launchMethod.folderArgument": "Open with the project folder as an argument",
  "launchMethod.workingDirectory": "Start with the project folder as the working directory",
  "launch.noContextNote":
    "No task or session was created in the tool; open the project or start a new conversation inside the tool.",

  // Tool config dialog
  "toolConfig.titleEdit": "Edit tool config",
  "toolConfig.titleCreate": "Add tool",
  "toolConfig.descriptionEdit": "Update this tool's executable or command information.",
  "toolConfig.descriptionCreate":
    "Register a built-in or custom tool and record its local path.",
  "toolConfig.customTool": "Custom tool",
  "toolConfig.toolLabel": "Tool",
  "toolConfig.customOption": "Custom tool…",
  "toolConfig.toolHint": "Choose a built-in tool for auto-detection, or add a custom tool.",
  "toolConfig.typeAria": "Tool type",
  "toolConfig.nameLabelCustom": "Tool name",
  "toolConfig.nameLabelBuiltin": "Display name (optional)",
  "toolConfig.nameHint": "Leave blank to use the tool's default name.",
  "toolConfig.exeLabel": "Executable path",
  "toolConfig.exePlaceholder": "e.g. D:\\tools\\my-tool.exe",
  "toolConfig.exeHint": "Provide either an executable path or a command name.",
  "toolConfig.cmdLabel": "Command name",
  "toolConfig.cmdPlaceholder": "e.g. my-tool",
  "toolConfig.cmdHint": "A command looked up in the system PATH.",
  "toolConfig.resolvePrefix": "Resolved to:",
  "toolConfig.cmdNotFound":
    "Command not found in the system PATH; you can retry detection after saving.",
  "toolConfig.errName": "Enter a tool name.",
  "toolConfig.errConfig": "Provide an executable path or a command name.",
  "toolConfig.failed": "Failed to save the tool configuration.",

  // Tutorial center
  "tutorials.title": "Tutorials",
  "tutorials.description":
    "Official download, installation, initial setup and VibeAcross integration guidance for each AI coding tool.",
  "tutorials.searchPlaceholder": "Search tools, sections or keywords…",
  "tutorials.searchLabel": "Search tutorials",
  "tutorials.resultsLabel": "Tutorial search results",
  "tutorials.resultCount": "{count} matches",
  "tutorials.noResultsTitle": "No matching tutorial content",
  "tutorials.noResultsDescription":
    "Nothing found for \"{query}\". Try a different keyword.",
  "tutorials.anchorMissing":
    "The target section was not found; showing the top of the tutorial.",
  "tutorials.linkOpenFailed": "Could not open link",
  "tutorials.noneTitle": "No tutorial for this tool yet",
  "tutorials.noneDescription":
    "There is no dedicated tutorial for \"{name}\". Pick another tool from the list to see available tutorials.",
  "tutorials.browseOther": "Browse tutorials",
  "tutorials.tocLabel": "Tool tutorial list",
  "tutorials.sectionsLabel": "Sections",

  // Sessions page
  "sessions.title": "Sessions",
  "sessions.description": "Save and restore your workspace (project, tools and tasks) in one click.",
  "sessions.save": "Save Context",
  "sessions.needProjectTitle": "Create a project first",
  "sessions.needProjectBody":
    "A work context must reference a project. Create or import a project on the Projects page first.",
  "sessions.savedContexts": "Saved Contexts",
  "sessions.count": "{count} records, sorted by most recently used.",
  "sessions.emptyTitle": "No saved work context yet",
  "sessions.emptyDescription":
    "Save a project + tool + task combination to restore your workspace in one click.",

  // Session center (manage sessions across projects / AI tools)
  "sessionCenter.title": "Sessions",
  "sessionCenter.description":
    "View and manage AI sessions across projects and tools in one place.",
  "sessionCenter.refresh": "Refresh",
  "sessionCenter.refreshing": "Refreshing…",
  "sessionCenter.searchLabel": "Search sessions",
  "sessionCenter.searchPlaceholder": "Search sessions, projects or tools",
  "sessionCenter.projectFilterLabel": "Filter by project",
  "sessionCenter.toolFilterLabel": "Filter by tool",
  "sessionCenter.allProjects": "All projects",
  "sessionCenter.allTools": "All tools",
  "sessionCenter.sortLabel": "Sort by",
  "sessionCenter.sortActivity": "Recent activity",
  "sessionCenter.sortName": "Name",
  "sessionCenter.count": "{count} sessions",
  "sessionCenter.unnamed": "Untitled session",
  "sessionCenter.projectUnknown": "Unknown project",
  "sessionCenter.toolUnknown": "Unknown tool",
  "sessionCenter.loading": "Loading sessions…",
  "sessionCenter.emptyTitle": "No sessions yet",
  "sessionCenter.emptyDescription":
    "Sessions you run with AI tools inside projects will appear here.",
  "sessionCenter.noMatchTitle": "No matching sessions",
  "sessionCenter.noMatchDescription":
    "Try adjusting the search keyword or filters.",
  "sessionCenter.openProject": "Open project",
  "sessionCenter.openingProject": "Opening…",
  "sessionCenter.opened": "Opened session \u201c{name}\u201d",
  "sessionCenter.openProjectSuccess": "Opened \u201c{tool}\u201d in the project folder.",
  "sessionCenter.openFailed": "Failed to open session.",
  "sessionCenter.openProjectFailed": "Failed to open project.",
  "sessionCenter.nativeDeletedHint":
    "The native session has been deleted and can't be restored; you can clean up the local record.",
  "sessionCenter.renameTitle": "Rename session",
  "sessionCenter.refreshPartial":
    "Sessions reloaded, but syncing native sessions for {count} tool(s) failed; the list may not be up to date.",

  // Restore capability
  "restoreLevel.none": "Restore not supported",
  "restoreLevel.project": "Project restore · Level 1",
  "restoreLevel.session": "Session restore · Level 2",
  "restoreLevel.fullContext": "Full context · Level 3",
  "restoreStatus.success": "Last restore succeeded",
  "restoreStatus.failed": "Last restore failed",
  "session.unnamed": "Untitled work context",
  "sessionState.ready.label": "Ready",
  "sessionState.ready.detail": "The project folder and the development tool are both available.",
  "sessionState.projectMissing.label": "Project folder missing",
  "sessionState.projectMissing.detail":
    "The project folder was moved or deleted. Relocate it on the Projects page before restoring.",
  "sessionState.toolUnavailable.label": "Tool unavailable",
  "sessionState.toolUnavailable.detail":
    "The selected tool is not installed or its path is invalid. Reconfigure it on the Tools page.",
  "sessionState.needsConfiguration.label": "Needs configuration",
  "sessionState.needsConfiguration.detail":
    "No available development tool is selected. Choose a tool before restoring.",
  "sessionState.unsupported.label": "Unsupported by current tool",
  "sessionState.unsupported.detail":
    "The selected tool does not support controlled launch. Restore this project with another tool.",
  "sessionState.restoreFailed.label": "Last restore failed",
  "sessionState.restoreFailed.detail": "The last restore did not succeed; retry after fixing the issue.",

  // Work context list
  "sessionList.projectDeleted": "Project deleted",
  "sessionList.noTool": "No tool specified",
  "sessionList.viewInTasks": "View in Tasks",
  "sessionList.lastUsed": "Last used {time}",
  "sessionList.restoreWith": "Restore with",
  "sessionList.restoreWithAria": "Tool to use when restoring",
  "sessionList.byRecord": "Per record",
  "sessionList.restoring": "Restoring…",
  "sessionList.restore": "Restore",
  "sessionList.edit": "Edit work context",
  "sessionList.delete": "Delete work context",
  "sessionList.restoreFailed": "Failed to restore the session.",
  "sessionList.deleteFailed": "Failed to delete the session.",
  "sessionList.confirmDeleteTitle": "Delete session?",
  "sessionList.confirmDeleteDescription":
    "This deletes the restore record 「{name}」. It does not delete any project folder, task or tool data.",

  // Work context dialog
  "sessionDialog.titleEdit": "Edit work context",
  "sessionDialog.titleCreate": "Save work context",
  "sessionDialog.descriptionEdit": "Update the linked tool, task and name. The project cannot be changed.",
  "sessionDialog.descriptionCreate":
    "Save the current project + tool + task combination for one-click restore later.",
  "sessionDialog.projectLabel": "Project",
  "sessionDialog.toolLabel": "Development tool",
  "sessionDialog.toolNone": "Unspecified (choose on restore)",
  "sessionDialog.toolHint": "Only tools with controlled launch are listed.",
  "sessionDialog.taskLabel": "Linked task",
  "sessionDialog.taskNone": "No linked task",
  "sessionDialog.taskHint": "Optional. The work context remains usable after the task is deleted.",
  "sessionDialog.nameLabel": "Name",
  "sessionDialog.namePlaceholder": "e.g. Login feature development",
  "sessionDialog.nameHint": "Optional. Used to tell multiple contexts apart in the list.",
  "sessionDialog.errProject": "Select a project.",
  "sessionDialog.errLabel": "Keep the name within 120 characters.",
  "sessionDialog.failed": "Failed to save the work context.",
  "sessionDialog.needProjectTitle": "Create a project first",
  "sessionDialog.needProjectBody":
    "A work context must reference a project. Create or import a project on the Projects page first.",

  // Settings page
  "settings.title": "Settings",
  "settings.description": "App preferences and local data settings.",
  "settings.saveFailedTitle": "Failed to save settings",
  "settings.storageFailedTitle": "Failed to read the data directory",
  "settings.readStorageFailed": "Failed to read the data directory.",
  "settings.generalTitle": "General",
  "settings.generalDescription": "General behavior settings.",
  "settings.defaultFolderLabel": "Default project folder",
  "settings.defaultFolderDescription": "The default location for creating new projects.",
  "settings.defaultFolderAria": "Default project folder",
  "settings.languageLabel": "Interface language",
  "settings.languageDescription": "The display language of the app.",
  "settings.appearanceTitle": "Appearance",
  "settings.appearanceDescription": "Look and theme. Changes apply immediately across the app.",
  "settings.themeLabel": "Theme",
  "settings.themeDescription":
    "Choose a theme palette, or follow the system (light uses Cloud, dark uses Midnight).",
  "settings.themeAria": "Theme",
  "settings.themeMidnight": "Midnight",
  "settings.themeCloud": "Cloud",
  "settings.themeAurora": "Aurora",
  "settings.themeMint": "Mint",
  "settings.themeSunset": "Sunset",
  "settings.themeOled": "OLED",
  "settings.themeSystem": "System",
  "settings.toolsTitle": "Tools",
  "settings.toolsDescription": "Default behavior and detection settings for development tools.",
  "settings.defaultToolLabel": "Default development tool",
  "settings.defaultToolDescription": "The preferred tool when opening a project.",
  "settings.defaultToolAria": "Default development tool",
  "settings.notSetOption": "Not set",
  "settings.noDetectedTools": "No detected tools yet",
  "settings.toolConfigLabel": "Tool configuration",
  "settings.toolConfigDescription": "Detect and configure development tools installed on this machine.",
  "settings.openTools": "Open Tools",
  "settings.recoveryTitle": "Recovery",
  "settings.recoveryDescription":
    "Workspace recovery behavior. External programs are never launched automatically by default.",
  "settings.showLastLabel": "Show the last work context on startup",
  "settings.showLastDescription": "Show the last workspace on the Overview page for one-click restore.",
  "settings.autoRestoreLabel": "Auto-restore on startup",
  "settings.autoRestoreDescription":
    "Automatically launch the last project and tool when the app opens. Off by default.",
  "settings.manageContextLabel": "Manage work contexts",
  "settings.manageContextDescription": "View, save or delete work context records.",
  "settings.openSessions": "Open Sessions",
  "settings.recoveryNotice":
    "Auto-restore only rebuilds the Level 1 workspace (launch the tool and open the project folder). It does not restore third-party AI conversations. On failure it falls back to the normal screen.",
  "settings.dataTitle": "Data & Storage",
  "settings.dataDescription": "How local data is stored.",
  "settings.localFirstLabel": "Local first",
  "settings.localFirstDescription":
    "VibeAcross stores its data on this machine and never uploads it to any server.",
  "settings.localBadge": "Local storage",
  "settings.dataDirLabel": "Data directory",
  "settings.dataDirDescription": "Where the SQLite database and config files are stored.",
  "settings.dbFileLabel": "Database file",
  "settings.dbFileDescription": "Stores projects, tasks and settings.",
  "settings.aboutTitle": "About",
  "settings.aboutDescription": "Product or version information.",
  "settings.aboutVersion": "Version {version}",
  "settings.viewAbout": "View About",
  "settings.setDefaultToolFailed": "Failed to set the default tool.",

  // Data backup & restore
  "backup.groupTitle": "Data backup & restore",
  "backup.groupDescription":
    "Create a database backup on this machine, or restore from a backup file. Useful for migration or safekeeping.",
  "backup.backupLabel": "Back up data",
  "backup.backupDescription":
    "Export projects, tasks, tool configurations, work contexts and settings into a single backup file.",
  "backup.backupAction": "Create backup",
  "backup.saving": "Backing up…",
  "backup.restoreLabel": "Restore data",
  "backup.restoreDescription":
    "Restore from a backup file, replacing current data; a protective backup of the current data is kept automatically.",
  "backup.restoreAction": "Choose backup file",
  "backup.reading": "Reading…",
  "backup.successTitle": "Backup complete",
  "backup.successBody": "Saved to {name} ({count} records).",
  "backup.failedTitle": "Backup failed",
  "backup.overwriteTitle": "Overwrite existing file?",
  "backup.overwriteBody": "The file {name} already exists. Overwrite it?",
  "backup.overwriteConfirm": "Overwrite",
  "backup.restoreInvalidTitle": "This file cannot be used",
  "backup.restoreConfirmTitle": "Confirm data restore",
  "backup.restoreConfirmDescription":
    "This will replace current data with the backup {name}.",
  "backup.restoreConfirmAction": "Overwrite and restore",
  "backup.restoreWarning":
    "Current projects, tasks, tool configurations, work contexts and settings will all be replaced.",
  "backup.restoreProtectiveNote":
    "A protective backup of the current data is created first; a failed restore rolls back automatically.",
  "backup.restoreSuccessTitle": "Restore complete",
  "backup.restoreSuccessBody": "Restored from {name}; the interface has reloaded.",
  "backup.restoreFailedTitle": "Restore failed",
  "backup.noSourceCodeTitle": "About the backup scope",
  "backup.noSourceCodeNote":
    "The backup contains only the app database (projects, tasks, tool configurations, work contexts and settings); it does not include source code in your project folders.",
  "backup.countsLabel": "Contents",
  "backup.countProjects": "{count} projects",
  "backup.countTasks": "{count} tasks",
  "backup.countTools": "{count} tool configs",
  "backup.countSessions": "{count} work contexts",
  "backup.countSettings": "{count} settings",
  "backup.versionLabel": "Database version",
  "backup.createdLabel": "Created",

  // Diagnostics log
  "diagnostics.groupTitle": "Diagnostics log",
  "diagnostics.groupDescription":
    "View and export the native-session diagnostics log to share when reporting a problem.",
  "diagnostics.statusLabel": "Log status",
  "diagnostics.statusDescription": "Current state of the local diagnostics log.",
  "diagnostics.statusEmpty": "No log yet",
  "diagnostics.statusPresent": "Log available ({size})",
  "diagnostics.pathLabel": "Log location",
  "diagnostics.pathDescription":
    "Where the diagnostics log is stored on this machine.",
  "diagnostics.exportLabel": "Export diagnostics log",
  "diagnostics.exportDescription":
    "Save the diagnostics log as a .log file so it can be shared.",
  "diagnostics.exportAction": "Export log",
  "diagnostics.exporting": "Exporting…",
  "diagnostics.successTitle": "Export complete",
  "diagnostics.successBody": "Saved to {name}.",
  "diagnostics.failedTitle": "Failed to export diagnostics log",
  "diagnostics.overwriteTitle": "Overwrite existing file?",
  "diagnostics.overwriteBody": "The file {name} already exists. Overwrite it?",
  "diagnostics.overwriteConfirm": "Overwrite",
  "diagnostics.noteTitle": "About the diagnostics log",
  "diagnostics.note":
    "The log only records native-session interface probing and requests/responses for troubleshooting. It contains no conversation content and is never uploaded automatically.",
  "diagnostics.actionsLabel": "Log actions",
  "diagnostics.actionsDescription": "View, locate, export or clear the diagnostics log.",
  "diagnostics.viewAction": "View log",
  "diagnostics.openAction": "Show in folder",
  "diagnostics.clearAction": "Clear log",
  "diagnostics.viewFailedTitle": "Failed to read diagnostics log",
  "diagnostics.openFailedTitle": "Failed to show log location",
  "diagnostics.clearFailedTitle": "Failed to clear diagnostics log",
  "diagnostics.clearedTitle": "Cleared",
  "diagnostics.clearedBody": "The diagnostics log has been cleared.",
  "diagnostics.refreshAction": "Refresh",
  "diagnostics.viewerTitle": "Diagnostics log",
  "diagnostics.viewerDescription": "Most recent log content (up to the last 256 KB).",
  "diagnostics.viewerLoading": "Loading…",
  "diagnostics.viewerEmpty": "No log content yet.",
  "diagnostics.viewerTruncated": "The content is large; only the end is shown.",
  "diagnostics.clearConfirmTitle": "Clear diagnostics log?",
  "diagnostics.clearConfirmBody": "This deletes the current log file and cannot be undone.",
  "diagnostics.clearConfirmAction": "Clear",

  // File dialogs
  "dialog.saveBackup": "Save backup file",
  "dialog.pickBackup": "Choose backup file",
  "dialog.backupFilter": "VibeAcross backups",
  "dialog.saveDiagnostics": "Save diagnostics log",
  "dialog.diagnosticsFilter": "Diagnostics log",

  // Workspace auto restore
  "workspace.autoRestore.fallbackName": "last work context",
  "workspace.autoRestore.success": "Auto-restored 「{name}」.",
  "workspace.autoRestore.failed": "Failed to auto-restore 「{name}」.",

  // Global search
  "search.open": "Search",
  "search.title": "Global search",
  "search.description": "Search projects, tasks and work contexts; project files are not read.",
  "search.placeholder": "Search projects, tasks, work contexts…",
  "search.resultsAria": "Search results",
  "search.groupProjects": "Projects",
  "search.groupTasks": "Tasks",
  "search.groupSessions": "Work contexts",
  "search.startHint": "Type a keyword to search project names / notes, task titles / descriptions and work context names.",
  "search.noResults": "No results for 「{query}」.",
  "search.pathMissing": "Path missing",
  "search.failed": "Search failed.",
  "search.notDesktopTitle": "Search unavailable",
  "search.hintNavigate": "Navigate",
  "search.hintOpen": "Open",
  "search.scopeHint": "Project source is not scanned",

  // Task ↔ project / context linkage
  "taskList.openProject": "Open project 「{name}」",
  "sessionList.openProject": "Open project 「{name}」",
  "taskDialog.contextTitle": "Project context",
  "taskDialog.openProject": "Open project",
  "taskDialog.contextsLabel": "Work contexts",
  "taskDialog.noContexts": "This project has no work contexts yet.",
  "taskDialog.createContext": "Go to work contexts",
  "taskDialog.contextUnavailable": "Desktop runtime unavailable; cannot check.",

  // Project × tool association & session run
  "projectTools.sectionTitle": "AI tools & sessions",
  "projectTools.description":
    "Associate the development tools available to this project and choose the current tool used to run sessions.",
  "projectTools.currentLabel": "Current tool",
  "projectTools.currentNone": "(no current tool selected)",
  "projectTools.currentRequired": "Select a current tool before running.",
  "projectTools.noTools": "No AI tools are associated with this project yet.",
  "projectTools.noInstalled":
    "No available (detected) tools on this machine yet. Detect or add one on the Tools page first.",
  "projectTools.goTools": "Go to Tools",
  "projectTools.addLabel": "Add tool",
  "projectTools.addPlaceholder": "Select a tool to associate",
  "projectTools.add": "Add",
  "projectTools.addNone": "No tools available to add",
  "projectTools.sessionCount": "{count} sessions",
  "projectTools.remove": "Remove association",
  "projectTools.removeTitle": "Remove tool association?",
  "projectTools.removeBody":
    "This removes the association between 「{tool}」 and 「{project}」 and deletes {count} local session records for this tool. Conversations inside the tool are not deleted.",
  "projectTools.loadFailed": "Failed to load associated tools.",
  "projectTools.addFailed": "Failed to add tool association.",
  "projectTools.removeFailed": "Failed to remove tool association.",
  "projectTools.switchFailed": "Failed to switch the current tool.",
  "projectTools.run": "Run",

  // Native session run / chooser dialog
  "aiSession.title": "Run session",
  "aiSession.description": "In 「{project}」 using 「{tool}」.",
  "aiSession.toolLabel": "Switch tool",
  "aiSession.projectLabel": "Project",
  "aiSession.historyStateAvailable": "History readable",
  "aiSession.historyStateAvailableDesc":
    "Past sessions for this tool were read successfully.",
  "aiSession.historyStateSourceMissing": "No history source found",
  "aiSession.historyStateSourceMissingDesc":
    "This tool has no history source on this machine yet (for example, no session has been produced, or the directory / database has not been created). This is not an error.",
  "aiSession.historyStateUnreadable": "History source unreadable",
  "aiSession.historyStateUnreadableDesc":
    "The history source was found but cannot be read right now; it may be in use, blocked by permissions, or malformed.",
  "aiSession.historyStateStructureUnsupported":
    "History structure not supported yet",
  "aiSession.historyStateStructureUnsupportedDesc":
    "This tool stores its history in a private or encrypted structure that VibeAcross cannot safely parse, so no sessions are listed.",
  "aiSession.loading": "Loading sessions…",
  "aiSession.skippedNoticeTitle": "Some past sessions were not adopted",
  "aiSession.skippedNoticeBody":
    "{count} past session(s) belonged to a project that was removed. To avoid mistaking them for this project's sessions when a project is re-created at the same path, VibeAcross does not adopt them automatically; they remain in the tool and can be viewed there.",
  "aiSession.emptyTitle": "No past sessions yet",
  "aiSession.emptyDescription":
    "Create a new session for this tool, or start a conversation directly in the tool.",
  "aiSession.retry": "Retry",
  "aiSession.refresh": "Refresh",
  "aiSession.loadFailed": "Failed to load sessions.",
  "aiSession.newSession": "New session",
  "aiSession.nameLabel": "Session name",
  "aiSession.namePlaceholder": "e.g. Login feature work",
  "aiSession.nameHint": "Optional. Leave blank to let the tool name it.",
  "aiSession.create": "Create & open",
  "aiSession.creating": "Creating…",
  "aiSession.createFailed": "Failed to create session.",
  "aiSession.restore": "Continue session",
  "aiSession.restoring": "Restoring…",
  "aiSession.restoreFailed": "Failed to restore session.",
  "aiSession.rename": "Rename",
  "aiSession.renameFailed": "Failed to rename session.",
  "aiSession.nameEmpty": "Session name cannot be empty.",
  "aiSession.nameTooLong": "Session name must be 120 characters or fewer.",
  "aiSession.syncNativeLabel": "Also rename the title in the tool",
  "aiSession.syncNativeHint":
    "Available only when the tool supports it; by default only the display name in VibeAcross changes.",
  "aiSession.localOnlyNote":
    "Renaming by default only changes the display name in VibeAcross; the title inside the tool is not changed.",
  "aiSession.nativeDeletedRenameHint":
    "The native session has been deleted, so its title cannot be changed in the tool; the local display name can still be edited.",
  "aiSession.deleteTitle": "Delete session",
  "aiSession.deleteConfirmName": "Delete the session \"{name}\"?",
  "aiSession.deleteContext": "Project: {project}; AI tool: {tool}.",
  "aiSession.deleteContextProject": "Project",
  "aiSession.deleteContextTool": "Tool",
  "aiSession.deleteContextSession": "Session",
  "aiSession.deleteContextScope": "Scope",
  "aiSession.deleteScopeLabel": "Choose deletion scope",
  "aiSession.deleteScopeLocal": "Only the record in VibeAcross",
  "aiSession.deleteScopeLocalDesc":
    "Removes only VibeAcross's record for this session; the native session inside the AI tool is not deleted.",
  "aiSession.deleteScopeNative": "Only the session in the AI tool",
  "aiSession.deleteScopeNativeDesc":
    "Attempts to delete the native session inside the AI tool and keeps the record in VibeAcross.",
  "aiSession.deleteScopeNativeNote":
    "After deletion, the local record may no longer be usable to restore the session.",
  "aiSession.deleteScopeBoth": "Delete both",
  "aiSession.deleteScopeBothDesc":
    "Deletes the native session inside the AI tool and removes the matching record in VibeAcross.",
  "aiSession.deleteScopeBothNote":
    "This may be irreversible; proceed with care.",
  "aiSession.deleteScopeNoNativeId":
    "This session has no native session id, so the session inside the tool cannot be located and deleted.",
  "aiSession.deleteScopeNativeUnsupported":
    "{tool} does not support deleting native sessions.",
  "aiSession.deleteScopeNativeChecking":
    "Checking tool capabilities; native deletion is not available yet.",
  "aiSession.deleteScopeNativeAlreadyDeleted":
    "The native session is already marked as deleted; only the local record can be cleaned up.",
  "aiSession.deleteLocalAction": "Delete local record",
  "aiSession.deleteContinue": "Continue",
  "aiSession.deleteConfirmAction": "Delete permanently",
  "aiSession.deleteNativeConfirmTitle": "Confirm native session deletion",
  "aiSession.deleteNativeImpact":
    "This deletes the real session inside the AI tool, not just the record in VibeAcross, and may be irreversible.",
  "aiSession.deleteFailed": "Failed to delete session.",
  "aiSession.deletedWithNative":
    "Deleted session \"{name}\" and its native session inside the tool.",
  "aiSession.deletedLocalOnly":
    "Deleted the local record for \"{name}\" (the native session inside the tool was kept).",
  "aiSession.deletedNativeOnly":
    "Deleted the native session inside the tool; the local record in VibeAcross was kept and marked as native-deleted.",
  "aiSession.deleteNativeAlreadyGoneOnly":
    "The native session no longer exists in the tool; the local record in VibeAcross was kept and marked as native-deleted.",
  "aiSession.deletePartialNativeOnly":
    "The native session was deleted, but cleaning up the local VibeAcross record failed: {reason} You can retry the local cleanup.",
  "aiSession.deletedBothNativeAlreadyGone":
    "The native session did not exist in the tool; the local record in VibeAcross was cleaned up.",
  "aiSession.lastUsed": "Last used {time}",
  "aiSession.updatedAt": "Updated {time}",
  "aiSession.statusActive": "Restorable",
  "aiSession.statusArchived": "Archived",
  "aiSession.statusNativeDeleted": "Native session deleted",
  "aiSession.statusMissing": "Session no longer exists",
  "aiSession.statusProjectMissing": "Project directory missing",
  "aiSession.statusUnsupported": "Restore not supported by this tool",
  "aiSession.statusLocalOnly": "Local record only",
  "aiSession.unsupportedTitle": "This tool does not support listing sessions",
  "aiSession.unsupportedBody":
    "{tool} cannot list sessions in VibeAcross yet; only local records already in VibeAcross are shown.",
  "aiSession.createUnsupportedTitle": "This tool does not support creating sessions",
  "aiSession.openTool": "Open tool",
  "aiSession.openingTool": "Opening…",
  "aiSession.openToolSuccess": "Opened 「{tool}」 in the project directory.",
  "aiSession.openToolFailed": "Failed to open the tool.",
  "aiSession.openToolHint": "Cannot open this tool here right now: {reason}",
  "aiSession.projectDirInvalid":
    "The project directory is unavailable, so sessions cannot run. Relocate it in the project details first.",
  "aiSession.toolUnavailable":
    "The selected tool is currently unavailable. Reconfigure it on the Tools page.",
  "aiSession.notDesktop":
    "Not running in the desktop app; session features are unavailable.",
  "aiSession.successCreated": "Created and opened session 「{name}」.",
  "aiSession.successCreatedNoLaunch":
    "Created session 「{name}」 but could not open it automatically: {reason}",
  "aiSession.successRestored": "Restored session 「{name}」.",
  "aiSession.noToolsTitle": "No detected tool available",
  "aiSession.noTools":
    "No AI tool has been detected yet. Detect or configure one on the Tools page first.",

  // Shared context (per-project Markdown file)
  "claudeRef.sectionTitle": "Claude Code reference entry (CLAUDE.md)",
  "claudeRef.description":
    "Maintain a VibeAcross-managed block in the project root CLAUDE.md that references the shared context using Claude Code's supported @.vibeacross/context.md import syntax. The context body is never copied, and your other content is never changed.",
  "claudeRef.enableCreate": "Create CLAUDE.md and link",
  "claudeRef.confirmEnableCreateIntro":
    "A new CLAUDE.md file will be created in the project root:",
  "claudeRef.conflict":
    "CLAUDE.md was modified externally after the preview, so the write was cancelled to avoid overwriting. Reload and try again.",
  "claudeRef.compatTitle": "Claude Code reading of the shared context",
  "claudeRef.compatVerified":
    "The official docs state that the @ import in CLAUDE.md inlines the shared context at startup.",
  "claudeRef.compatUnverified":
    "Whether this entry actually loads the shared context has not been verified in a real Claude Code environment.",
  "claudeRef.compatNote":
    "Creating the entry only means the reference was generated in a supported form; it does not mean it was verified in a real environment, nor that the model will read it.",

  // OpenCode reference entry (instructions field of the project root opencode.json / opencode.jsonc)
  "opencodeRef.sectionTitle": "OpenCode reference entry (opencode.json)",
  "opencodeRef.description":
    "Add a .vibeacross/context.md entry to the instructions field of the project root opencode.json / opencode.jsonc so new OpenCode sessions load the shared context at startup. Only this VibeAcross-managed entry is added or removed; comments, indentation and your other configuration (model, plugins, permissions, etc.) are kept as-is.",
  "opencodeRef.enableCreate": "Create opencode.json and link",
  "opencodeRef.confirmEnableCreateIntro":
    "A new opencode.json file will be created in the project root:",
  "opencodeRef.conflict":
    "opencode.json was modified externally after the preview, so the write was cancelled to avoid overwriting. Reload and try again.",
  "opencodeRef.compatTitle": "OpenCode reading of the shared context",
  "opencodeRef.compatVerified":
    "The official docs state that the instructions field of opencode.json is merged into the context, and that OpenCode does not resolve @ references in AGENTS.md, so instructions is the supported way to load it.",
  "opencodeRef.compatUnverified":
    "Whether this entry actually loads the shared context has not been verified in a real OpenCode session.",
  "opencodeRef.compatNote":
    "A successful write only means the reference config was generated in a supported form; it does not mean it was verified in a real environment, nor that the model will read it.",

  // In-app update
  "update.sectionTitle": "App update",
  "update.groupDescription":
    "Check for and install new versions of VibeAcross. Updates come from the official open-source repository and are signature-verified before install.",
  "update.autoLabel": "Check for updates automatically",
  "update.autoDescription":
    "Check for new versions on startup. The app only goes online to fetch the update manifest after you turn this on. Off by default.",
  "update.checkLabel": "Check for updates",
  "update.checkDescription": "Manually check whether an update is available.",
  "update.check": "Check for updates",
  "update.checking": "Checking…",
  "update.upToDate": "You're up to date",
  "update.upToDateHint": "Version {version} is the latest.",
  "update.available": "New version {version} available",
  "update.currentVersion": "Current version: {version}",
  "update.download": "Download update",
  "update.downloading": "Downloading… {percent}%",
  "update.downloadingUnknown": "Downloading…",
  "update.ready": "Update downloaded and ready to install",
  "update.readyTitle": "Update ready",
  "update.readyDescription":
    "Version {version} has been downloaded. Install and restart now?",
  "update.installNow": "Install and restart",
  "update.restartLater": "Later",
  "update.installing": "Installing…",
  "update.releaseNotes": "Release notes",
  "update.lastChecked": "Last checked: {time}",
  "update.errorTitle": "Update failed",
  "update.errorGeneric": "Update failed. Please try again later.",
  "update.errorInvalidResponse":
    "Could not fetch a valid update manifest (the update source returned 404/403, non-JSON content, or a manifest missing required fields). Make sure this release publishes a latest.json.",
  "update.errorNotDesktop":
    "Not running in the desktop app; updates are unavailable.",
  "update.errorNetwork": "Network connection failed; could not fetch the update.",
  "update.errorInvalidVersion":
    "The version in the update manifest is invalid: {version}",
  "update.errorDownload": "Failed to download the update.",
  "update.errorSignature":
    "The update package failed signature verification; installation was aborted.",
  "update.errorInstall": "Failed to install the update.",
};
