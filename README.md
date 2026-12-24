# 个人知识库 Agent 工作台

用户上传资料 → 后端建索引（向量 + 知识图谱）→ 通过 dsh 编排的 agent 对话检索/回答，
并由定时流水线主动发现资料中的潜在价值。

Monorepo：Turborepo 统一管理 pnpm workspace（JS/TS）+ Cargo workspace（Rust）。
架构与数据流详见 [docs/architecture.md](docs/architecture.md)，重大决策见 [docs/adr/](docs/adr/)。

## 仓库结构

```
apps/
  web/          # 用户前端（对话、生成式 UI、主动发现推送）
  admin/        # 管理端（用户管理、入库状态、配额）
  server/       # Rust 后端（认证、入库流水线、检索服务、MCP server、发现流水线）
packages/
  api-client/   # 由 Rust OpenAPI 生成的 TS 客户端（禁止手改）
  ui/           # 共享 UI 组件（含生成式 UI 组件注册表）
crates/         # Rust 内部库：retrieval（LightRAG 封装）、graph-analysis（结构计算）、
                #   sanitizer（脱敏管道）、mcp-server
docs/
  architecture.md   # 完整架构图与数据流（改动架构前必读）
  api-contract.md   # API 契约生成流程
  adr/              # 架构决策记录
infra/          # docker compose（dsh、redis、postgres）
```

## 快速开始

```bash
# 前置：需要 pnpm 与 cargo（rustup 安装的 ~/.cargo/bin 需在 PATH，见 ~/.zshrc 的 cargo env 行）
pnpm install                 # 安装 JS 依赖
pnpm dev                     # turbo 并发起 web(3000) + admin(3001) + server(8080)
pnpm mock:llm                # 另开终端：本地 mock LLM（127.0.0.1:8777），测试用这个
docker compose -f infra/docker-compose.yml up -d   # dsh（占位镜像）+ redis + postgres
```

## 构建 / 测试 / 质量

```bash
pnpm build                   # 全量构建（含 Rust，target 走 turbo 本地缓存）
pnpm test                    # JS 测试（vitest）+ Rust 测试
cargo test -p <crate>        # Rust 单 crate 测试
cargo clippy -- -D warnings  # Rust 必须零警告
pnpm lint / pnpm typecheck
```

## API 契约（前后端边界）

```bash
pnpm gen:api-client          # Rust OpenAPI → packages/api-client（生成目录禁止手改）
```

契约的唯一事实来源是 Rust 端的 utoipa 注解。脚手架阶段以
`apps/server/openapi.json`（fixture）作为生成输入，并有集成测试强制 fixture 与
Rust 注解一致；接入真实构建后可用
`cargo run -p kb-server --example gen-openapi > apps/server/openapi.json` 刷新。
详见 [docs/api-contract.md](docs/api-contract.md)。

## 硬性禁区（违反即返工）

1. 密钥永不进前端（只存在于后端环境变量与 dsh 的 DSH_HOME）。
2. 禁止手改 `packages/api-client/`（改契约 = 改 Rust API → `pnpm gen:api-client`）。
3. 数据出口必须过 `sanitizer` 脱敏管道。
4. MCP 工具签名禁止 `user_id` 参数（身份只能从会话上下文解析）。
5. 禁止把 dsh 暴露公网（只绑 127.0.0.1，`Config::validate` 强制校验）。
6. 禁止重建 LightRAG 索引（只做增量插入；确需重建先提 ADR）。
7. 前端禁止渲染模型输出的原始 HTML/JS（只允许组件注册表 + JSON props）。
8. Rust 禁止 `unsafe`（workspace 级 `forbid`）；错误 typed，禁止裸 `unwrap`/`expect` 上生产路径。
9. 测试 LLM 调用用 `pnpm mock:llm`，禁止打真实模型 API。
10. dsh 插件只装受信任来源。

完整规则与教训见 [AGENTS.md](AGENTS.md)。

## 当前实现状态（脚手架）

- web/admin：Next.js 骨架 + 生成式 UI 注册表接入，数据面 TODO。
- server：axum + utoipa 骨架；`/healthz`、`/api/openapi.json`、`/api/v1/query`
  （mock 检索 + 脱敏演示）可用，其余端点返回 501。
- crates：类型与算法骨架（图连通性/桥接/孤岛/标签传播、脱敏规则引擎、MCP 工具注册与分派），
  均带测试；LightRAG HTTP 客户端待接入。
- infra：dsh 为占位镜像，待替换为可用镜像后 `docker compose up -d` 才完整可用。
