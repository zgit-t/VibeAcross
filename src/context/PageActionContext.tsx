import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";
import type { ReactNode } from "react";

/** 当前页面提供给命令面板的动作命令（不承载危险删除）。 */
export interface PageCommand {
  id: string;
  label: string;
  hint?: string;
  icon?: ReactNode;
  keywords?: string[];
  run: () => void;
}

export interface PageActionsState {
  /** 命令栏主操作槽（唯一主按钮）。 */
  primary?: ReactNode;
  /** 命令栏主操作右侧的次要操作（最多 1 个图标按钮）。 */
  secondary?: ReactNode;
  /** 当前页可执行的命令（命令面板「页面动作」组）。 */
  commands: PageCommand[];
}

type ActionSlot = "primary" | "secondary";
type RegisterAction = (slot: ActionSlot, node: ReactNode) => () => void;
type RegisterCommands = (commands: PageCommand[]) => () => void;

const RegisterActionContext = createContext<RegisterAction | null>(null);
const RegisterCommandsContext = createContext<RegisterCommands | null>(null);
const PageActionsStateContext = createContext<PageActionsState>({
  commands: [],
});

/**
 * 页面动作上下文：页面注册命令栏主/次操作槽与命令面板页面动作；
 * 命令栏与命令面板只读状态。注册函数与状态拆分为两个 Context，
 * 页面侧不会因槽位更新而重渲染。
 */
export function PageActionProvider({ children }: { children: ReactNode }) {
  const [primary, setPrimary] = useState<ReactNode>(undefined);
  const [secondary, setSecondary] = useState<ReactNode>(undefined);
  const [commands, setCommands] = useState<PageCommand[]>([]);

  const registerAction = useCallback<RegisterAction>((slot, node) => {
    const setter = slot === "primary" ? setPrimary : setSecondary;
    setter(node);
    return () => {
      setter((current) => (current === node ? undefined : current));
    };
  }, []);

  const registerCommands = useCallback<RegisterCommands>((next) => {
    setCommands(next);
    return () => {
      setCommands((current) => (current === next ? [] : current));
    };
  }, []);

  const state = useMemo<PageActionsState>(
    () => ({ primary, secondary, commands }),
    [primary, secondary, commands],
  );

  return (
    <RegisterActionContext.Provider value={registerAction}>
      <RegisterCommandsContext.Provider value={registerCommands}>
        <PageActionsStateContext.Provider value={state}>
          {children}
        </PageActionsStateContext.Provider>
      </RegisterCommandsContext.Provider>
    </RegisterActionContext.Provider>
  );
}

/** 页面注册命令栏主操作（primary）或次要图标操作（secondary）。 */
export function useRegisterPageAction(
  slot: ActionSlot,
  node: ReactNode | null | undefined,
): void {
  const register = useContext(RegisterActionContext);
  useEffect(() => {
    if (!register || node === null || node === undefined) {
      return;
    }
    return register(slot, node);
  }, [register, slot, node]);
}

/** 页面注册命令面板「页面动作」命令列表。 */
export function useRegisterPageCommands(commands: PageCommand[]): void {
  const register = useContext(RegisterCommandsContext);
  useEffect(() => {
    if (!register) {
      return;
    }
    return register(commands);
  }, [register, commands]);
}

/** 命令栏 / 命令面板读取当前页面注册的动作。 */
export function usePageActions(): PageActionsState {
  return useContext(PageActionsStateContext);
}
