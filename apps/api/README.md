# Ahri-Mem（双路召回记忆系统 MCP Server）

面向 LLM Agent 的记忆系统。核心设计：

- **双路召回**：路径 A 实时索引（当前问题向量直接检索记忆）；路径 B 情景扩展（情景标签圈定候选记忆）。
- **预取指针而非内容**：情景标签是轻量描述，不占多少 token。
- **v0.1 简化**：轨迹预测不在本版本实现（见 DESIGN.md 的 TODO(v0.2)）。

## 启动

1. （可选）使用 PostgreSQL 后端时先起库：

   ```bash
   docker compose up -d      # 仅 DATABASE_URL 为 postgresql:// 时需要
   ```

2. 启动 MCP server（stdio）；数据库由 `DATABASE_URL` 的协议自动区分：默认
   `sqlite:///ahrimem.db`（首次连接在当前运行目录建库并按 `init.sql` 建表），
   设为 `postgresql://...` 时按 `init_pg.sql` 建表。
   Embedding 使用 fastembed 本地 ONNX 模型（不需要外部服务），首次调用会自动下载模型权重
   并缓存到 `apps/api/.fastembed`（已加入 .gitignore）：

   ```bash
   uv run --env-file .env python -m ahrimem.server
   ```

3. 在 MCP 客户端中配置本 server，stdio 命令为 `uv run --env-file .env python -m ahrimem.server`。

## 环境变量（均有默认值）

| 变量 | 默认值 |
|---|---|
| DATABASE_URL | sqlite:///ahrimem.db（sqlite:// 或 postgresql:// 协议自动选后端） |
| EMBED_MODEL | BAAI/bge-small-zh-v1.5 |
| EMBED_DIM | 512 |
| SCENARIO_MATCH_THRESHOLD | 0.75 |

## 工具

统一前缀 `ahri_`，均带 `session_id` 参数。服务端不做 LLM 抽取，事实与情景由调用方（dsh 插件用用户当前模型抽取）传入。

1. `ahri_add_message(session_id, role, content)`：采集原始对话（无 LLM，<10ms）。
2. `ahri_remember(session_id, content, scenarios=None)`：显式写入一条记忆（embedding + 去重 + 情景匹配）。
3. `ahri_ingest(session_id, facts, scenarios=None)`：批量写入调用方已抽取好的事实与情景。
4. `ahri_recall(session_id, query="", top_k=5)`：双路召回 + 融合打分。
5. `ahri_forget(session_id, memory_id=0, text="")`：按 ID 或相似度删除。
6. `ahri_list_scenarios(session_id)`：会话活跃情景 + 全局 top-10。

## 测试

```bash
uv run --env-file .env pytest tests/
```

冒烟测试数据库使用临时 SQLite 文件；embedding 走本地 fastembed 模型（首次运行需下载权重）。
