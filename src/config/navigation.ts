import {
  BookOpen,
  FolderKanban,
  LayoutDashboard,
  ListTodo,
  MessagesSquare,
  Settings,
  Wrench,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { TranslationKey } from "../i18n";
import type { ViewId } from "../types/navigation";

export interface NavItem {
  id: ViewId;
  /** 导航标签的翻译键。 */
  labelKey: TranslationKey;
  icon: LucideIcon;
}

/** Studio Rail 分组（D1.3 §1）：工作 / 资源 / 系统。 */
export const WORK_NAV: NavItem[] = [
  { id: "home", labelKey: "nav.home", icon: LayoutDashboard },
  { id: "projects", labelKey: "nav.projects", icon: FolderKanban },
  { id: "sessions", labelKey: "nav.sessions", icon: MessagesSquare },
  { id: "tasks", labelKey: "nav.tasks", icon: ListTodo },
];

export const RESOURCE_NAV: NavItem[] = [
  { id: "tools", labelKey: "nav.tools", icon: Wrench },
  { id: "tutorials", labelKey: "nav.tutorials", icon: BookOpen },
];

/** 左轨底部系统入口。 */
export const SYSTEM_NAV: NavItem[] = [
  { id: "settings", labelKey: "nav.settings", icon: Settings },
];

/** 全部页面导航（命令面板等使用）。 */
export const ALL_NAV: NavItem[] = [
  ...WORK_NAV,
  ...RESOURCE_NAV,
  ...SYSTEM_NAV,
];
