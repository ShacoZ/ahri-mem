# ADR-0001：初始脚手架技术选型

- 状态：accepted
- 日期：2026-12-24

## 背景

仓库从零起步（只有 AGENTS.md），需要一次性确定 monorepo 形态、
Web 框架、Rust 后端框架、契约生成方式与验证手段。

## 决策

1. **JS/TS 侧：pnpm workspace + Turborepo。**
   `pnpm dev` 由 turbo 并发拉起 web/admin/server；Rust 构建的
   `target` 目录作为 turbo 任务输出走本地缓存（AGENTS.md 要求），
   `crates/**`、`Cargo.toml`、`Cargo.lock` 纳入 `globalDependencies`
   保证缓存失效正确。
2. **web/admin：Next.js（App Router）+ React 19。**
   生成式 UI 与 SSE 推送都需要 React 流式/事件能力，App Router 契合；
   admin 复用同一技术栈降低维护面。
3. **packages/ui：源码直出（无构建步骤），Next `transpilePackages` 消费。**
   内部组件库先不引入打包器；生成式 UI 注册表（白名单 + 纯 JSON props）
   在 `@kb/ui` 内实现，lint（`react/no-danger`）与测试（全库扫描
   `dangerouslySetInnerHTML`）双重兜底禁区 7。
4. **Rust 后端：axum 0.8 + utoipa 5。**
   唯一公网入口；`/api/openapi.json` 输出契约 JSON。
   **Swagger UI 暂缓接入**：`utoipa-swagger-ui` 8.x 的 axum 集成只支持
   axum 0.7，与 axum 0.8 的 `Router` 不兼容（其 9/10 对应 utoipa 6，
   属独立升级事项，另提 ADR）。
5. **TS 客户端：openapi-typescript + openapi-fetch。**
   生成器 `scripts/gen-api-client.mjs` 全量重写 `packages/api-client/src/`，
   模板代码也由生成器写出，保证该目录 100% 生成（禁区 2）。
   **消费方式为源码直出**（无构建步骤，与 `@kb/ui` 一致）：web/admin 通过
   `transpilePackages` 直接编译 `src/`，避免 dist 与 `.d.ts` 拷贝的漂移问题。
6. **契约 fixture 机制：** 脚手架阶段以 `apps/server/openapi.json` 为
   生成输入（本地无 cargo 也可生成客户端）；集成测试强制 fixture 与
   utoipa 注解路径集合一致，接入 cargo 后用 `gen-openapi` example 刷新。
7. **mock LLM：零依赖 Node 服务 `scripts/mock-llm.mjs`**（OpenAI 兼容子集，
   127.0.0.1:8777）。测试与开发一律走它（禁区 9）。
8. **Rust crates 边界：** retrieval（`Retriever` trait + mock/LightRAG 客户端）、
   graph-analysis（连通分量/桥接/孤岛/标签传播/演化）、sanitizer
   （规则引擎，构造期编译正则，运行期无错误路径）、mcp-server
   （工具注册 + JSON-RPC 分派，`ToolSpec::new` 强制拒绝 schema 含
   `user_id`，禁区 4）。
9. **Rust 安全约束编译期落地：** workspace 级
   `unsafe_code = "forbid"` + `clippy all = "deny"`（禁区 8）。
10. **Rust edition 2021、rust-version 1.75**：兼容面优先；async fn in trait
    经 `async-trait`（对象安全需要）。

## 后果

- 正面：契约流程、禁区 2/3/4/7/8 均有代码级强制，而非仅靠文档约定。
- 代价：Next.js/axum 骨架代码多但业务逻辑多为 stub（501），
  后续实现需按 `docs/architecture.md` 第 7 节的依赖顺序推进；
  turbo 缓存 Rust `target` 目录体积大，若缓存命中率不佳可回退为
  `cache: false`（另提 ADR）。
- 风险：fixture 与 utoipa 注解的 drift 靠测试兜底；LightRAG HTTP API
  版本未锁定，接入时需再次确认（后续 ADR）。
