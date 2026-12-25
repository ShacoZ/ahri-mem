# AGENTS.md

## 项目是什么

个人知识库 agent 工作台：用户上传资料 → 后端建索引（向量 + 知识图谱）→ 通过 dsh
编排的 agent 对话检索/回答，并由定时流水线主动发现资料中的潜在价值。
Monorepo：Turborepo 统一管理 pnpm workspace（JS/TS）+ Cargo workspace（Rust）。

## 当前仓库状态

**脚手架已创建**（2026-12）：`package.json`、`pnpm-workspace.yaml`、`Cargo.toml`、
`infra/`、`docs/` 均已落地，快速命令可直接执行。已知例外：
`infra/dsh.Dockerfile` 已创建（从 deepseek-ai/deepseek-harness 源码构建 dsh 镜像，Web UI 端口 3080），
但 `infra/docker-compose.yml` 的 dsh 仍为占位 `image`、端口 3100 未对齐实际 3080，待接入；
后端业务逻辑多为 stub（返回 501），按 `docs/architecture.md` 第 7 节逐步实现。

## 快速命令

### 安装与运行
- `pnpm install`                             # 安装 JS 依赖
- `pnpm dev`                                 # turbo 并发起 web + admin + server（开发）
- `pnpm --filter server dev`                 # 单独起 Rust 后端
- `docker compose up -d`                     # 启动 dsh（agent 运行时，容器内）
- `pnpm mock:llm`                            # 本地 mock LLM server，测试用这个，别打真实 API

### 构建
- `pnpm build`                               # 全量构建
- `pnpm --filter server build`               # Rust 构建（target 走 turbo 本地缓存）

### 测试与质量
- `pnpm test`                                # JS 测试（vitest）
- `cargo test -p <crate>`                    # Rust 测试
- `cargo clippy -- -D warnings`              # Rust 必须零警告
- `pnpm lint` / `pnpm typecheck`

### API 契约（前后端边界）
- OpenAPI 契约唯一事实来源 = Rust 注解（`mod.rs` 的 `#[openapi]` + `routes.rs` 的 `#[utoipa::path]`），
  **禁止手改 `apps/server/openapi.json`**；改 API 后先重新生成：
  `cargo run -p kb-server --example gen-openapi > apps/server/openapi.json`
- 改了 API 结构（路径/参数/schema）：再跑 `pnpm gen:api-client` 重新生成 packages/api-client
- 生成目录：`packages/api-client/`，**禁止手改**（见禁区）
- 文档注释 `///` 会被 utoipa 提取为 summary；多行 `///` 会全并进 summary（`\n` 连接），
  要分开标题/描述须用 `#[utoipa::path(..., description = "...")]`；tag 分组与 info 标题在 `mod.rs` 的 `#[openapi]` 里设置。

## 仓库结构

```
apps/
  web/          # 用户前端（对话、生成式 UI、主动发现推送）
  admin/        # 管理端（用户管理、入库状态、配额）
  server/       # Rust 后端（认证、入库流水线、检索服务、MCP server、发现流水线）
packages/
  api-client/   # 由 Rust OpenAPI 生成的 TS 客户端
  ui/           # 共享 UI 组件（含生成式 UI 组件注册表）
crates/         # Rust 内部库：retrieval（LightRAG 封装）、graph-analysis（结构计算）、
                #   sanitizer（脱敏管道）、mcp-server
docs/
  architecture.md   # 完整架构图与数据流（改动架构前必读）
  adr/              # 架构决策记录，重大决策先读再动手
infra/          # docker compose（dsh、redis、postgres）
```

## 架构要点

- 数据流：前端 → Rust 后端（边车/BFF，唯一公网入口）→ dsh（仅 127.0.0.1）→ MCP 工具 → 检索服务。
- 在线问答双轨：简单问题后端直调 LLM；复杂问题转 dsh agentic 循环（经 `search_knowledge` MCP 工具）。
- 入库是异步流水线：上传 → COS → 解析/OCR → 切块 → 脱敏 → LightRAG 建图（MQ 排队，前端查进度）。
- 主动发现：cron → 图结构计算（社区/桥接/孤岛/演化）→ LLM 评审候选 → SSE 推送前端，反馈回流。
- 详细说明见 `docs/architecture.md`，不要凭印象改数据流。

## 硬性禁区（违反即返工）

1. **密钥永不进前端**：任何 token/密钥只存在于后端环境变量和 dsh 的 DSH_HOME。
2. **禁止手改 `packages/api-client/`**：改契约 = 改 Rust API → 跑 `pnpm gen:api-client`。
3. **数据出口必须过脱敏管道**：检索结果、推送文案、任何要进 LLM 上下文的资料，出口一律
   经 `sanitizer`；新增数据出口时必须接，不能绕过。
4. **MCP 工具签名禁止 user_id 参数**：身份只能从会话绑定的服务端上下文解析，行级过滤写死在数据层。
5. **禁止把 dsh 暴露公网**：dsh 只绑 127.0.0.1，外部访问一律走 Rust 后端。
6. **禁止重建 LightRAG 索引**：建图是逐 chunk 的 LLM 调用，成本高；只做增量插入。
   确需重建时，先提 ADR 说明理由。
7. **前端禁止渲染模型输出的原始 HTML/JS**：只允许"组件注册表 + JSON props"（生成式 UI 铁律）。
8. **Rust 禁止 `unsafe`**（除非 ADR 批准）；错误必须 typed，禁止裸 `unwrap`/`expect` 上生产路径。
9. **测试 LLM 调用用 `pnpm mock:llm`**，禁止测试用例打真实模型 API。
10. **dsh 插件只装受信任来源**：插件与 dsh 同进程、同权限，来源不明一律拒。

## 约定

- **提交信息**：Conventional Commits（feat/fix/refactor/docs/chore），scope 用目录名
  （如 `feat(server): ...`、`fix(web): ...`）。
- **命名**：Rust snake_case；TS 文件 camelCase、组件 PascalCase、常量 UPPER_SNAKE_CASE。
- **错误处理**：Rust 用 thiserror 定义域错误，不向上抛裸 anyhow；TS 用 typed error 对象。
- **改动跨端（前端 + 后端 + 契约）时**：先改契约 → 生成 client → 两端一起改，禁止只改一头。
- **新增依赖**：能少则少；Rust 依赖加进 Cargo.toml 前确认无重复功能。

## 文档索引

- 改架构/数据流 → 先读 `docs/architecture.md`，重大变更在 `docs/adr/` 留记录。
- 改 API → 看 `docs/api-contract.md` 的生成流程。
- 接新 MCP 工具 → 看 `crates/mcp-server/` 的既有实现，工具签名与身份解析约定照抄。

## 本文件的维护规则

本文件只写"已经发生过的教训"，不写推测性规则。AI 每次踩坑返工后，
把教训压缩成一条禁区补进来；长期未触发、已过时的规则删掉。保持本文件 <300 行。
