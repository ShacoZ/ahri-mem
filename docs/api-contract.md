# API 契约与生成流程

前后端边界：**契约的唯一事实来源是 Rust 端的 utoipa 注解**（`apps/server/src/api/`）。
`packages/api-client/` 是纯生成产物，**禁止手改（禁区 2）**。

## 生成流程

```bash
# 1. 改 Rust API（utoipa::path 注解 + DTO schema）
# 2. 刷新契约 fixture（把 Rust 注解序列化为 OpenAPI JSON）
cargo run -p kb-server --example gen-openapi > apps/server/openapi.json
# 3. 生成 TS 客户端（重写 packages/api-client/src/{schema.d.ts,index.ts}）
pnpm gen:api-client
```

`pnpm gen:api-client` 支持 `--spec <file|url>` 覆盖输入源；
默认读取 `apps/server/openapi.json`。

## 一致性护栏

- 集成测试 `apps/server/tests/api_test.rs::fixture_matches_rust_contract` 强制
  fixture 的路径集合与 Rust 注解完全一致：改了 API 却没刷新 fixture，
  `cargo test` 直接失败。
- 脚手架阶段（本地无 cargo 时）fixture 可作为独立事实来源使用；
  一旦 `cargo` 可用，必须按上面的流程刷新。

## 跨端改动顺序（禁止只改一头）

1. 改契约（Rust utoipa 注解）→ 刷新 fixture。
2. `pnpm gen:api-client` 生成客户端。
3. 后端 handler 与前端调用方一起改。
4. `pnpm typecheck && pnpm test` 全绿后提交。

## 约束

- 手改 `packages/api-client/` 的任何文件都会被下一次生成覆盖，且违反禁区 2。
- 前端只通过 `@kb/api-client` 访问后端，不允许散落裸 `fetch` 调契约端点
  （SSE 等流式端点除外，需在注释中说明）。
