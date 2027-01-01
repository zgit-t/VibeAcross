/**
 * 以固定并发上限执行异步任务，结果按输入顺序返回（`Promise.allSettled` 语义）。
 *
 * 单个任务失败不影响其它任务执行；`limit` 至少为 1，且不超过任务数。
 */
export async function runWithConcurrency<T, R>(
  items: readonly T[],
  limit: number,
  worker: (item: T, index: number) => Promise<R>,
): Promise<PromiseSettledResult<R>[]> {
  const results: PromiseSettledResult<R>[] = new Array(items.length);
  if (items.length === 0) {
    return results;
  }
  const size = Math.max(1, Math.min(Math.floor(limit), items.length));
  let cursor = 0;

  async function lane(): Promise<void> {
    for (;;) {
      const index = cursor;
      cursor += 1;
      if (index >= items.length) {
        return;
      }
      try {
        results[index] = {
          status: "fulfilled",
          value: await worker(items[index], index),
        };
      } catch (reason) {
        results[index] = { status: "rejected", reason };
      }
    }
  }

  await Promise.all(Array.from({ length: size }, () => lane()));
  return results;
}
