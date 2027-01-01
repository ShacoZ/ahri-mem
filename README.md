# Ahri-Mem（双路召回记忆系统）

面向 LLM Agent 的记忆系统：双路召回（实时索引 + 情景扩展）、预取情景指针而非内容。
通过 MCP server 暴露 `ahri_*` 工具，并由 dsh 插件在 agent loop 中自动接入读写。

Monorepo：Turborepo 管理 pnpm workspace（JS/TS）。

## 仓库结构

```
apps/
  api/          # Python MCP server（双路召回记忆系统，见 apps/api/README.md）
packages/
  dsh-plugin-ahri-mem/  # dsh 插件：在 agent loop 中读写记忆
scripts/        # mock-llm 等本地工具脚本
```

## 快速开始

```bash
# api 依赖：uv；embedding 用 fastembed 本地模型（首次运行自动下载权重）；数据库默认 SQLite，首次启动自动在当前运行目录创建
cd apps/api
uv run --env-file .env python -m ahrimem.server   # 启动 MCP server（stdio）

# 可选 PostgreSQL + pgvector 后端：docker compose up -d 后将 DATABASE_URL 设为 postgresql://...
```

## 测试与质量

```bash
cd apps/api && uv run --env-file .env pytest tests/   # 冒烟测试
pnpm test / pnpm lint / pnpm typecheck               # JS/TS 侧（turbo）
pnpm mock:llm                                        # 本地 mock LLM（127.0.0.1:8777）
```

## 数据模型

双后端由 `DATABASE_URL` 协议自动区分：默认 SQLite（`sqlite:///ahrimem.db`，运行目录下建库），
可选 PostgreSQL + pgvector（`postgresql://...`）。
详见 [apps/api/init.sql](apps/api/init.sql)、[apps/api/init_pg.sql](apps/api/init_pg.sql) 与 [apps/api/DESIGN.md](apps/api/DESIGN.md)：
`sessions`、`messages`、`memories`、`scenarios`、`memory_scenarios` 五张表（另有 `meta` 记录向量维度），
`memories`/`scenarios` 不落 `user_id`，身份由会话上下文解析。

## 硬性禁区（违反即返工）

1. 密钥不进仓库（只存在于环境变量与 dsh 的 DSH_HOME）。
2. MCP 工具签名禁止 `user_id` 参数（身份只能从会话上下文解析）。
3. 禁止把 dsh 暴露公网（只绑 127.0.0.1）。
4. 测试 LLM 调用用 `pnpm mock:llm`，禁止打真实模型 API。
5. dsh 插件只装受信任来源。

完整规则与约定见 [AGENTS.md](AGENTS.md)。
