/**
 * 当前窗口 label（Tauri 宿主注入）；非桌面环境回退 `main`。
 *
 * 事件来源判定（忽略自身窗口发出的 `data-changed` / `theme-changed`）依赖该值。
 */
export function currentWindowLabel(): string {
  if (typeof window === "undefined") {
    return "main";
  }
  const internals = (
    window as unknown as {
      __TAURI_INTERNALS__?: {
        metadata?: { currentWindow?: { label?: string } };
      };
    }
  ).__TAURI_INTERNALS__;
  return internals?.metadata?.currentWindow?.label ?? "main";
}
