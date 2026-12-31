import {
  BookOpen,
  CornerDownLeft,
  FolderKanban,
  ListTodo,
  MessagesSquare,
  Search,
  Wrench,
} from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import type { KeyboardEvent, ReactNode } from "react";
import { createPortal } from "react-dom";
import { useApp } from "../../context/AppContext";
import { usePageActions } from "../../context/PageActionContext";
import { useTheme } from "../../context/ThemeProvider";
import { useI18n } from "../../i18n";
import type { TranslationKey } from "../../i18n";
import { ALL_NAV } from "../../config/navigation";
import { isDesktopRuntime, toErrorMessage } from "../../services/backend";
import { globalSearch } from "../../services/search";
import { listTools } from "../../services/tools";
import { searchTutorials } from "../../features/tutorials/search";
import { sessionName } from "../workspace/meta";
import { Spinner } from "../../components/ui/Spinner";
import { useFocusTrap } from "../../components/ui/useFocusTrap";
import type { SearchResults, ToolEntry } from "../../types/domain";
import type { ThemeMode } from "../../types/navigation";
import styles from "./CommandPalette.module.css";

const THEME_OPTIONS: { mode: ThemeMode; labelKey: TranslationKey }[] = [
  { mode: "midnight", labelKey: "settings.themeMidnight" },
  { mode: "cloud", labelKey: "settings.themeCloud" },
  { mode: "aurora", labelKey: "settings.themeAurora" },
  { mode: "mint", labelKey: "settings.themeMint" },
  { mode: "sunset", labelKey: "settings.themeSunset" },
  { mode: "oled", labelKey: "settings.themeOled" },
  { mode: "system", labelKey: "settings.themeSystem" },
];

type PaletteGroupId =
  | "navigation"
  | "theme"
  | "pageActions"
  | "projects"
  | "tasks"
  | "sessions"
  | "tools"
  | "tutorials";

interface PaletteItem {
  id: string;
  group: PaletteGroupId;
  label: string;
  meta?: string;
  icon?: ReactNode;
  keywords?: string[];
  onActivate: () => void;
}

interface PaletteGroup {
  id: PaletteGroupId;
  label: string;
  items: PaletteItem[];
}

const DEBOUNCE_MS = 160;
const RESULT_LIMIT = 5;

function matchesQuery(item: PaletteItem, needle: string): boolean {
  const haystack = [item.label, item.meta, ...(item.keywords ?? [])]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  return haystack.includes(needle);
}

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
}

/**
 * 全局命令面板（D1.3 §1 / §7.3）：导航、主题切换、当前页动作与对象搜索；
 * 不含危险删除。空查询展示导航 / 主题 / 页面动作，输入后搜索项目、任务、
 * 工作上下文、工具与教程（防抖 160 ms）。
 */
export function CommandPalette({ open, onClose }: CommandPaletteProps) {
  const {
    navigate,
    openProject,
    openTask,
    openSession,
    openTutorial,
  } = useApp();
  const { t, locale } = useI18n();
  const { mode: themeMode, setMode } = useTheme();
  const actions = usePageActions();
  const desktop = isDesktopRuntime();

  const listId = useId();
  const panelRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const itemRefs = useRef<Array<HTMLButtonElement | null>>([]);

  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);
  const [results, setResults] = useState<SearchResults | null>(null);
  const [tools, setTools] = useState<ToolEntry[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const requestId = useRef(0);

  useFocusTrap(open, panelRef, { initialFocusRef: inputRef, onEscape: onClose });

  const trimmed = query.trim();
  const needle = trimmed.toLowerCase();

  // 打开时重置查询；关闭时作废未返回的请求。
  useEffect(() => {
    if (open) {
      setQuery("");
      setActiveIndex(0);
      setResults(null);
      setTools(null);
      setSearchError(null);
      setLoading(false);
    } else {
      requestId.current += 1;
      setLoading(false);
    }
  }, [open]);

  // 输入后防抖查询：项目 / 任务 / 工作上下文（global_search）+ 工具（list_tools）。
  useEffect(() => {
    if (!open) {
      return;
    }
    const id = ++requestId.current;
    if (!trimmed || !desktop) {
      setResults(null);
      setTools(null);
      setLoading(false);
      setSearchError(null);
      return;
    }
    setLoading(true);
    const timer = window.setTimeout(() => {
      Promise.all([globalSearch(trimmed, RESULT_LIMIT), listTools()])
        .then(([searchResults, toolState]) => {
          if (requestId.current !== id) {
            return;
          }
          setResults(searchResults);
          setTools(toolState.entries);
          setSearchError(null);
        })
        .catch((cause) => {
          if (requestId.current !== id) {
            return;
          }
          setResults(null);
          setTools(null);
          setSearchError(toErrorMessage(cause, t("search.failed")));
        })
        .finally(() => {
          if (requestId.current === id) {
            setLoading(false);
          }
        });
    }, DEBOUNCE_MS);
    return () => window.clearTimeout(timer);
  }, [open, trimmed, desktop, t]);

  // 查询变化后回到首项；结果数量变化时收敛高亮下标。
  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  // 教程搜索为本地数据，同步过滤。
  const tutorialResults = trimmed
    ? searchTutorials(trimmed, locale).slice(0, RESULT_LIMIT)
    : [];

  const toolMatches =
    trimmed && tools
      ? tools
          .filter((entry) =>
            [
              entry.name,
              entry.vendor,
              entry.executablePath ?? "",
              entry.commandName ?? "",
            ]
              .join(" ")
              .toLowerCase()
              .includes(needle),
          )
          .slice(0, RESULT_LIMIT)
      : [];

  // 命令项：导航 + 主题 + 当前页动作；空查询显示全部，输入后按文案过滤。
  const navigationItems: PaletteItem[] = ALL_NAV.map((item) => {
    const Icon = item.icon;
    return {
      id: `nav-${item.id}`,
      group: "navigation",
      label: t(item.labelKey),
      icon: <Icon size={16} strokeWidth={1.75} aria-hidden="true" />,
      keywords: [item.id],
      onActivate: () => navigate(item.id),
    };
  });

  const themeItems: PaletteItem[] = THEME_OPTIONS.map((option) => ({
    id: `theme-${option.mode}`,
    group: "theme",
    label: t(option.labelKey),
    meta: option.mode === themeMode ? t("palette.currentTheme") : undefined,
    keywords: [option.mode],
    onActivate: () => {
      void setMode(option.mode);
    },
  }));

  const pageCommandItems: PaletteItem[] = actions.commands.map((command) => ({
    id: `command-${command.id}`,
    group: "pageActions",
    label: command.label,
    meta: command.hint,
    icon: command.icon ?? (
      <CornerDownLeft size={16} strokeWidth={1.75} aria-hidden="true" />
    ),
    keywords: command.keywords,
    onActivate: command.run,
  }));

  function filterCommands(items: PaletteItem[]): PaletteItem[] {
    return needle
      ? items.filter((item) => matchesQuery(item, needle))
      : items;
  }

  const groups: PaletteGroup[] = [];
  const navFiltered = filterCommands(navigationItems);
  if (navFiltered.length > 0) {
    groups.push({
      id: "navigation",
      label: t("palette.navigation"),
      items: navFiltered,
    });
  }
  const themeFiltered = filterCommands(themeItems);
  if (themeFiltered.length > 0) {
    groups.push({
      id: "theme",
      label: t("palette.theme"),
      items: themeFiltered,
    });
  }
  const commandsFiltered = filterCommands(pageCommandItems);
  if (commandsFiltered.length > 0) {
    groups.push({
      id: "pageActions",
      label: t("palette.pageActions"),
      items: commandsFiltered,
    });
  }

  if (trimmed) {
    const projectItems: PaletteItem[] = (results?.projects ?? [])
      .slice(0, RESULT_LIMIT)
      .map((project) => ({
        id: `project-${project.id}`,
        group: "projects",
        label: project.name,
        meta: project.path,
        icon: <FolderKanban size={16} strokeWidth={1.75} aria-hidden="true" />,
        onActivate: () => openProject(project.id),
      }));
    if (projectItems.length > 0) {
      groups.push({
        id: "projects",
        label: t("palette.groupProjects"),
        items: projectItems,
      });
    }

    const taskItems: PaletteItem[] = (results?.tasks ?? [])
      .slice(0, RESULT_LIMIT)
      .map((entry) => ({
        id: `task-${entry.task.id}`,
        group: "tasks",
        label: entry.task.title,
        meta: entry.projectName,
        icon: <ListTodo size={16} strokeWidth={1.75} aria-hidden="true" />,
        onActivate: () => openTask(entry.task.id),
      }));
    if (taskItems.length > 0) {
      groups.push({
        id: "tasks",
        label: t("palette.groupTasks"),
        items: taskItems,
      });
    }

    const sessionItems: PaletteItem[] = (results?.sessions ?? [])
      .slice(0, RESULT_LIMIT)
      .map((session) => ({
        id: `session-${session.id}`,
        group: "sessions",
        label: sessionName(session),
        meta: [session.projectName, session.toolName, session.taskTitle]
          .filter(Boolean)
          .join(" · "),
        icon: (
          <MessagesSquare size={16} strokeWidth={1.75} aria-hidden="true" />
        ),
        onActivate: () => openSession(session.id),
      }));
    if (sessionItems.length > 0) {
      groups.push({
        id: "sessions",
        label: t("palette.groupSessions"),
        items: sessionItems,
      });
    }

    const toolItems: PaletteItem[] = toolMatches.map((entry) => ({
      id: `tool-${entry.id}`,
      group: "tools",
      label: entry.name,
      meta: [entry.vendor, entry.executablePath ?? entry.commandName]
        .filter(Boolean)
        .join(" · "),
      icon: <Wrench size={16} strokeWidth={1.75} aria-hidden="true" />,
      onActivate: () => navigate("tools", { toolId: entry.toolId }),
    }));
    if (toolItems.length > 0) {
      groups.push({
        id: "tools",
        label: t("palette.groupTools"),
        items: toolItems,
      });
    }

    const tutorialItems: PaletteItem[] = tutorialResults.map((hit) => ({
      id: `tutorial-${hit.toolId}-${hit.anchor}`,
      group: "tutorials",
      label: `${hit.toolName} · ${hit.sectionTitle}`,
      meta: hit.snippet,
      icon: <BookOpen size={16} strokeWidth={1.75} aria-hidden="true" />,
      onActivate: () => openTutorial(hit.toolId, hit.toolName, hit.anchor),
    }));
    if (tutorialItems.length > 0) {
      groups.push({
        id: "tutorials",
        label: t("palette.groupTutorials"),
        items: tutorialItems,
      });
    }
  }

  const flatItems: PaletteItem[] = groups.flatMap((group) => group.items);
  const flatIndexById = new Map(flatItems.map((item, index) => [item.id, index]));
  const safeIndex =
    flatItems.length === 0 ? -1 : Math.min(activeIndex, flatItems.length - 1);
  const activeItem = safeIndex >= 0 ? flatItems[safeIndex] : undefined;

  useEffect(() => {
    setActiveIndex((index) => {
      if (flatItems.length === 0) {
        return 0;
      }
      return Math.min(index, flatItems.length - 1);
    });
  }, [flatItems.length]);

  useEffect(() => {
    if (safeIndex >= 0) {
      itemRefs.current[safeIndex]?.scrollIntoView?.({ block: "nearest" });
    }
  }, [safeIndex]);

  function activate(item: PaletteItem) {
    item.onActivate();
    onClose();
  }

  function handleKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (flatItems.length === 0) {
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setActiveIndex((safeIndex + 1) % flatItems.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActiveIndex((safeIndex - 1 + flatItems.length) % flatItems.length);
    } else if (event.key === "Home") {
      event.preventDefault();
      setActiveIndex(0);
    } else if (event.key === "End") {
      event.preventDefault();
      setActiveIndex(flatItems.length - 1);
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (activeItem) {
        activate(activeItem);
      }
    }
  }

  if (!open) {
    return null;
  }

  return createPortal(
    <div
      className={styles.overlay}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={panelRef}
        className={styles.panel}
        role="dialog"
        aria-modal="true"
        aria-label={t("palette.title")}
        tabIndex={-1}
      >
        <div className={styles.inputRow}>
          <Search className={styles.inputIcon} size={18} aria-hidden="true" />
          <input
            ref={inputRef}
            type="text"
            className={styles.input}
            role="combobox"
            aria-expanded={flatItems.length > 0}
            aria-controls={listId}
            aria-activedescendant={
              activeItem ? `palette-opt-${activeItem.id}` : undefined
            }
            aria-label={t("palette.placeholder")}
            placeholder={t("palette.placeholder")}
            value={query}
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => setQuery(event.target.value)}
            onKeyDown={handleKeyDown}
          />
          {loading && <Spinner size={16} />}
        </div>

        <div
          className={styles.results}
          id={listId}
          role="listbox"
          aria-label={t("palette.title")}
        >
          {groups.map((group) => (
            <div
              key={group.id}
              className={styles.group}
              role="group"
              aria-label={group.label}
            >
              <div className={styles.groupHeader}>{group.label}</div>
              {group.items.map((item) => {
                const index = flatIndexById.get(item.id) ?? 0;
                const active = index === safeIndex;
                return (
                  <button
                    key={item.id}
                    id={`palette-opt-${item.id}`}
                    ref={(element) => {
                      itemRefs.current[index] = element;
                    }}
                    type="button"
                    role="option"
                    aria-selected={active}
                    className={`${styles.item} ${active ? styles.itemActive : ""}`}
                    onMouseEnter={() => setActiveIndex(index)}
                    onClick={() => activate(item)}
                  >
                    {item.icon && (
                      <span className={styles.itemIcon}>{item.icon}</span>
                    )}
                    <span className={styles.itemText}>
                      <span className={styles.itemLabel}>{item.label}</span>
                      {item.meta && (
                        <span className={styles.itemMeta}>{item.meta}</span>
                      )}
                    </span>
                  </button>
                );
              })}
            </div>
          ))}

          {trimmed && loading && flatItems.length === 0 && (
            <p className={styles.empty}>{t("palette.searching")}</p>
          )}
          {trimmed && !loading && !searchError && flatItems.length === 0 && (
            <p className={styles.empty}>
              {t("search.noResults", { query: trimmed })}
            </p>
          )}
          {searchError && (
            <p className={styles.error} role="alert">
              {searchError}
            </p>
          )}
        </div>

        {trimmed && !desktop && (
          <p className={styles.note}>{t("palette.desktopOnly")}</p>
        )}

        <div className={styles.footer}>
          <span className={styles.hint}>
            <kbd className={styles.kbd}>↑</kbd>
            <kbd className={styles.kbd}>↓</kbd>
            {t("search.hintNavigate")}
          </span>
          <span className={styles.hint}>
            <kbd className={styles.kbd}>↵</kbd>
            {t("search.hintOpen")}
          </span>
          <span className={styles.hint}>
            <kbd className={styles.kbd}>Esc</kbd>
            {t("common.close")}
          </span>
        </div>
      </div>
    </div>,
    document.body,
  );
}
