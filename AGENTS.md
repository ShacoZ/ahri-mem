# AGENTS.md

## 项目是什么

Ahri-Mem：面向 LLM Agent 的记忆系统（双路召回：实时索引 + 情景扩展）。
Python MCP server 暴露记忆工具；dsh 插件接入 agent loop 自动读写记忆。

## 当前仓库状态

- `apps/api`：Python MCP server（fastmcp + SQLite/PostgreSQL 双后端），说明见 `apps/api/README.md`、`apps/api/DESIGN.md`。
- `packages/dsh-plugin-ahri-mem`：dsh 插件源码（TS），事件与工具调用 API 待与 dsh 实际版本对齐。

## 快速命令

- `pnpm install`                             # 安装 JS 依赖
- `cd apps/api && uv run --env-file .env python -m ahrimem.server`  # 起 MCP server（stdio，首次自动创建 ahrimem.db）
- `cd apps/api && uv run --env-file .env pytest tests/`            # 冒烟测试
- `pnpm mock:llm`                            # 本地 mock LLM server，测试用这个，别打真实 API
- `pnpm typecheck`                           # TS 类型检查

## 仓库结构

```
apps/
  api/          # Python MCP server（双路召回记忆系统）
packages/
  dsh-plugin-ahri-mem/  # dsh 插件：在 agent loop 中读写记忆
scripts/        # mock-llm 脚本
```

## 架构要点

- 记忆系统经 MCP 工具暴露：`ahri_add_message`、`ahri_remember`、`ahri_recall`、`ahri_forget`、`ahri_list_scenarios`，均带 `session_id`。
- 双路召回：路径 A 实时索引（query embedding 检索记忆）；路径 B 情景扩展（情景标签圈定候选记忆）。
- 数据模型：双后端由 `DATABASE_URL` 协议自动区分（默认 `sqlite:///ahrimem.db`，运行目录建库；`postgresql://...` 走 pgvector），`init.sql` / `init_pg.sql` 建表，详见 `apps/api/DESIGN.md`。
- dsh 插件在每轮对话开始召回记忆注入上下文，每轮结束把字面原文落库，并用用户当前模型抽取事实/情景后调 `ahri_ingest` 入库（服务端不做 LLM 抽取）。

## 硬性禁区（违反即返工）

1. **密钥不进仓库**：任何 token/密钥只存在于环境变量和 dsh 的 DSH_HOME。
2. **MCP 工具签名禁止 user_id 参数**：身份只能从会话上下文解析。
3. **禁止把 dsh 暴露公网**：dsh 只绑 127.0.0.1。
4. **测试 LLM 调用用 `pnpm mock:llm`**，禁止测试用例打真实模型 API。
5. **dsh 插件只装受信任来源**：插件与 dsh 同进程、同权限，来源不明一律拒。

## 约定

- **提交信息**：Conventional Commits（feat/fix/refactor/docs/chore），scope 用目录名
  （如 `feat(api): ...`、`fix(dsh-plugin-ahri-mem): ...`）。
- **命名**：Python snake_case；TS 文件 camelCase、常量 UPPER_SNAKE_CASE。
- **新增依赖**：能少则少，加进 pyproject.toml / package.json 前确认无重复功能。

## 文档索引

- 记忆系统设计与数据模型 → `apps/api/DESIGN.md`、`apps/api/README.md`。

## 本文件的维护规则

本文件只写"已经发生过的教训"，不写推测性规则。AI 每次踩坑返工后，
把教训压缩成一条禁区补进来；长期未触发、已过时的规则删掉。保持本文件 <300 行。
