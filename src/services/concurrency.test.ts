import { describe, expect, it } from "vitest";
import { runWithConcurrency } from "./concurrency";

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

describe("runWithConcurrency", () => {
  it("并发数不超过上限，并按输入顺序返回结果", async () => {
    let active = 0;
    let maxActive = 0;
    const items = [0, 1, 2, 3, 4, 5, 6];
    const results = await runWithConcurrency(items, 2, async (item) => {
      active += 1;
      maxActive = Math.max(maxActive, active);
      await delay(2);
      active -= 1;
      return item * 10;
    });

    expect(maxActive).toBe(2);
    expect(results).toEqual(
      items.map((item) => ({ status: "fulfilled", value: item * 10 })),
    );
  });

  it("单个任务失败不阻断其它任务，失败项按 rejected 返回", async () => {
    const results = await runWithConcurrency([1, 2, 3], 2, async (item) => {
      if (item === 2) {
        throw new Error(`boom-${item}`);
      }
      return item;
    });

    expect(results[0]).toEqual({ status: "fulfilled", value: 1 });
    expect(results[1].status).toBe("rejected");
    expect(results[2]).toEqual({ status: "fulfilled", value: 3 });
  });

  it("空列表直接返回空结果，不调用 worker", async () => {
    let calls = 0;
    const results = await runWithConcurrency([], 2, async () => {
      calls += 1;
      return 1;
    });
    expect(results).toEqual([]);
    expect(calls).toBe(0);
  });

  it("上限小于 1 或大于任务数时按 1 / 任务数处理", async () => {
    let active = 0;
    let maxActive = 0;
    await runWithConcurrency([1, 2], 0, async () => {
      active += 1;
      maxActive = Math.max(maxActive, active);
      await delay(1);
      active -= 1;
      return 0;
    });
    expect(maxActive).toBe(1);
  });
});
