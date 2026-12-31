/**
 * 最小 Node 类型声明（项目未安装 @types/node）：
 * 仅声明测试读取 CSS 源文件所用的 `node:fs` / `node:url` 能力。
 */
declare module "node:fs" {
  export function readFileSync(path: string | URL, encoding: "utf8"): string;
  export function readdirSync(path: string): string[];
}

declare module "node:url" {
  export function fileURLToPath(url: string | URL): string;
}
