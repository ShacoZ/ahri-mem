# Ahri-Mem 设计

## 数据模型

双后端，由 `DATABASE_URL` 协议自动区分：默认 SQLite（`sqlite:///ahrimem.db`，单文件建在运行目录，
向量以 float32 BLOB 存储、进程内计算余弦）；`postgresql://...` 时走 PostgreSQL 16 + pgvector
（向量 `vector({EMBED_DIM})`、HNSW 索引）。5 张表结构一致：

- `messages`：原始对话轮次（role/turn/content）。
- `memories`：记忆（content + embedding BLOB + content_hash 去重 + importance）。
- `scenarios`：情景（description + embedding BLOB + weight）。
- `memory_scenarios`：记忆 ↔ 情景 多对多（ON DELETE CASCADE）。
- `sessions`：会话（active_scenario_ids JSON 文本缓存活跃情景）。

另有一张 `meta` 表记录 `embed_dim`：首次连接写入当前 `EMBED_DIM`，之后连接若维度不一致直接报错
（避免 SQLite 静默算错相似度 / PG 插入失败）；embedding 模型加载时也会校验实际输出维度与 `EMBED_DIM` 一致。

## 双路召回（v0.1）

- 路径 A：query embedding 直接对 memories 做余弦检索，取 top_k × 2。
- 路径 B：query embedding 检索 top-2 情景 + 会话活跃情景，经 memory_scenarios 圈出兄弟记忆（每情景最多 5 条）。
- 融合：A∪B 去重，每条打分 = 0.6×余弦相似度 + 0.25×近因 + 0.15×importance，取 top_k。

## TODO(v0.2)：轨迹预测

在语义空间中对情景做位置/速度/加速度外推，预测用户即将进入的情景，
提前预取候选记忆。v0.1 仅保留本占位与接口结构，不做实现。
