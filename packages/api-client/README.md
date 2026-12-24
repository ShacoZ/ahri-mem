# @kb/api-client

由 Rust 后端 OpenAPI 契约自动生成的 TS 客户端。**本目录禁止手改（禁区 2）。**

## 生成流程

1. 改 Rust API（utoipa 注解）。
2. 刷新契约 fixture（接入构建后）：
   `cargo run -p kb-server --example gen-openapi > apps/server/openapi.json`
3. `pnpm gen:api-client` → 重写 `src/schema.d.ts` 与 `src/index.ts`。

本包为源码直出（无构建步骤）：消费方（web/admin）通过 `transpilePackages`
直接编译 `src/`，与 `@kb/ui` 一致。

详见 [docs/api-contract.md](../../docs/api-contract.md)。
