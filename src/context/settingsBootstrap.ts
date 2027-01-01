import { getSettings } from "../services/settings";
import type { AppSettings } from "../types/domain";

let inflight: Promise<AppSettings> | null = null;

/**
 * 启动阶段共享的设置读取：ThemeProvider 与 AppContext 在同一提交内各调用一次，
 * 复用进行中的同一次 IPC（首屏往返只算一次）。
 *
 * 只在请求进行中合并；完成后即释放，之后的显式读取（设置页、保存前读取）
 * 仍直接调用 `getSettings()`，不会读到过期缓存。
 */
export function loadBootstrapSettings(): Promise<AppSettings> {
  if (inflight) {
    return inflight;
  }
  const task = Promise.resolve().then(() => getSettings());
  inflight = task;
  const release = () => {
    if (inflight === task) {
      inflight = null;
    }
  };
  void task.then(release, release);
  return task;
}
