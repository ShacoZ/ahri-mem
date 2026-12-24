#!/usr/bin/env node
/**
 * 契约生成器：Rust 端 OpenAPI（apps/server/openapi.json，或 --spec 指定的文件/URL）
 * → packages/api-client/src/{schema.d.ts,index.ts}。
 * 规则：packages/api-client 禁止手改（AGENTS.md 禁区 2）。
 * 用法: pnpm gen:api-client [--spec path|url]
 */
import { existsSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import openapiTS, { astToString } from "openapi-typescript";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const defaultSpec = path.join(repoRoot, "apps", "server", "openapi.json");
const outDir = path.join(repoRoot, "packages", "api-client", "src");
const template = path.join(repoRoot, "scripts", "templates", "api-client-index.ts");

function parseArgs(argv) {
  const specIndex = argv.indexOf("--spec");
  return { spec: specIndex >= 0 ? argv[specIndex + 1] : defaultSpec };
}

async function loadSpec(spec) {
  if (/^https?:\/\//.test(spec)) {
    const response = await fetch(spec);
    if (!response.ok) {
      throw new Error(`拉取 OpenAPI 失败: HTTP ${response.status} ${spec}`);
    }
    return response.text();
  }
  if (!existsSync(spec)) {
    throw new Error(`找不到 OpenAPI 文档: ${spec}`);
  }
  return readFile(spec, "utf8");
}

async function main() {
  const { spec } = parseArgs(process.argv.slice(2));
  const source = await loadSpec(spec);
  const document = JSON.parse(source);
  if (!document.openapi || !document.paths || typeof document.paths !== "object") {
    throw new Error(
      `不是合法的 OpenAPI 文档: ${spec}。先运行 ` +
        "`cargo run -p kb-server --example gen-openapi > apps/server/openapi.json`",
    );
  }
  // openapi-typescript v7 起返回 TS AST，需 astToString 序列化为 .d.ts 文本。
  const ast = await openapiTS(document, {});
  const schema = astToString(ast);
  await mkdir(outDir, { recursive: true });
  await writeFile(path.join(outDir, "schema.d.ts"), schema, "utf8");
  await writeFile(path.join(outDir, "index.ts"), await readFile(template, "utf8"), "utf8");
  const sourceLabel = /^https?:\/\//.test(spec) ? spec : path.relative(repoRoot, spec);
  console.log(`已生成 packages/api-client/src/{schema.d.ts,index.ts}（来源: ${sourceLabel}）`);
  console.log("提示: packages/api-client 禁止手改；改契约请改 Rust API 后重新运行本命令。");
}

main().catch((err) => {
  console.error(`[gen-api-client] ${err instanceof Error ? err.message : err}`);
  process.exit(1);
});
