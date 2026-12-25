# 架构与数据流

> 改动架构/数据流前必读。本文是系统骨架的唯一权威描述，与 [AGENTS.md](../AGENTS.md)
> 的禁区一一对应。重大变更须在 [docs/adr/](adr/) 留决策记录。

## 1. 系统上下文

```mermaid
graph LR
    subgraph 浏览器
        WEB[web 用户前端]
        ADMIN[admin 管理端]
    end
    subgraph 公网边界
        SRV[kb-server<br/>Rust 后端：唯一公网入口<br/>认证/入库/检索/MCP/发现]
    end
    subgraph 仅 127.0.0.1
        DSH[dsh agent 运行时]
        REDIS[(redis<br/>MQ/队列)]
        PG[(postgres<br/>任务/用户/元数据)]
        MOCK[mock-llm<br/>开发期 LLM]
        LRAG[LightRAG server<br/>向量+图谱索引]
    end
    WEB -->|HTTPS| SRV
    ADMIN -->|HTTPS| SRV
    SRV -->|回环地址| DSH
    DSH -->|MCP 工具<br/>search_knowledge| SRV
    SRV --> PG
    SRV --> REDIS
    SRV --> LRAG
    SRV -->|开发期| MOCK
    DSH --> MOCK
```

**边界铁律**：dsh 只绑 127.0.0.1（禁区 5），外部访问一律走 Rust 后端；
`kb-server` 的 `Config::validate` 会拒绝非回环的 `DSH_ENDPOINT`。
密钥只存在于后端环境变量与 dsh 的 `DSH_HOME`（禁区 1），永不进前端。

## 2. 入库流水线（异步）

```mermaid
sequenceDiagram
    participant U as 用户(web)
    participant S as kb-server
    participant COS as 对象存储
    participant Q as redis 队列
    participant W as 流水线 worker
    participant LR as LightRAG
    U->>S: POST /api/v1/ingest（预签名上传）
    S->>COS: 存储原始资料
    S->>Q: 入队(ingest job)
    S-->>U: 202 {ingest_id}
    loop 逐阶段
        W->>Q: 出队
        W->>W: 解析/OCR → 切块
        W->>W: sanitizer 脱敏（禁区 3）
        W->>LR: 增量插入 chunk（禁区 6：禁止重建索引）
        W->>S: 更新进度
    end
    U->>S: GET /api/v1/ingest/{ingest_id} 查进度
```

要点：

- 建图是逐 chunk 的 LLM 调用，成本高：只做增量插入，禁止重建（禁区 6），
  确需重建先提 ADR。
- 每个 chunk 进入索引前必须过 `crates/sanitizer` 脱敏管道（禁区 3）。
- 阶段顺序固定：`upload → parse → chunk → sanitize → index`
  （见 `apps/server/src/pipelines/ingest.rs` 的 `PIPELINE_STAGES`）。

## 3. 在线问答双轨

```mermaid
flowchart TD
    Q[POST /api/v1/query] --> R{复杂度判断}
    R -->|简单问题| D[后端直调 LLM]
    D -->|结果过脱敏管道| OUT[QueryResponse]
    R -->|复杂问题| A[dsh agentic 循环]
    A -->|search_knowledge MCP 工具| S[检索服务<br/>retrieval crate]
    S -->|命中文本过脱敏管道| A
    A --> OUT
```

- `mode: "agentic"` 转 dsh 循环，否则直调 LLM（脚手架：mode 由请求显式指定，
  复杂度判定 TODO）。
- MCP 工具签名禁止 `user_id`（禁区 4）：身份只能从服务端会话上下文解析
  （`apps/server/src/mcp.rs::resolve_session`），行级过滤写死在数据层。
- 所有进入 LLM 上下文与返回给用户的文本必须经过 `sanitizer`（禁区 3）。

## 4. 主动发现流水线

```mermaid
flowchart LR
    CRON[cron] --> GA[graph-analysis<br/>社区/桥接/孤岛/演化]
    GA --> CAND[候选发现]
    CAND --> LLM[LLM 评审<br/>开发期走 mock:llm]
    LLM -->|通过| SAN[sanitizer 脱敏]
    SAN --> SSE[SSE 推送 GET /api/v1/discoveries/stream]
    SSE --> FB[用户反馈<br/>POST .../feedback]
    FB -->|回流| CRON
```

- 结构计算实现在 `crates/graph-analysis`（连通分量/桥接边/孤岛/标签传播/快照演化）。
- 推送文案出库前必须过脱敏管道（禁区 3）；评审 LLM 调用禁打真实 API（禁区 9）。

## 5. 组件职责与约束

| 目录                      | 职责                                | 关键约束                                                        |
| ----------------------- | --------------------------------- | ----------------------------------------------------------- |
| `apps/web`              | 用户前端：对话、生成式 UI、主动发现推送             | 只渲染“组件注册表 + JSON props”（禁区 7）；`NEXT_PUBLIC_*` 只放非敏感配置（禁区 1） |
| `apps/admin`            | 管理端：用户管理、入库状态、配额                  | 同上                                                          |
| `apps/server`           | 认证、入库流水线、检索服务、MCP server、发现流水线    | 唯一公网入口；`unsafe` 禁用（workspace forbid）；错误 typed（禁区 8）         |
| `crates/retrieval`      | LightRAG 封装（`Retriever` trait）    | 只增量插入（禁区 6）；命中文本使用方须过脱敏                                     |
| `crates/graph-analysis` | 图结构计算                             | 纯计算，不接触密钥                                                   |
| `crates/sanitizer`      | 脱敏管道                              | 所有数据出口必须接入（禁区 3）                                            |
| `crates/mcp-server`     | MCP 工具注册与 JSON-RPC 分派             | schema 出现 `user_id` 直接注册失败（禁区 4）                            |
| `packages/api-client`   | 契约生成的 TS 客户端                      | 禁止手改（禁区 2）                                                  |
| `packages/ui`           | 共享 UI 组件 + 生成式 UI 注册表             | 白名单渲染；`dangerouslySetInnerHTML` 被 lint 与测试双重禁止（禁区 7）        |
| `infra`                 | docker compose：dsh、redis、postgres | 端口全部只绑 127.0.0.1（禁区 5）                                      |

## 6. 禁区 → 代码落点

| 禁区                       | 落点                                                                              |                                                                                 |
| ------------------------ | ------------------------------------------------------------------------------- | :------------------------------------------------------------------------------ |
| 1 密钥不进前端                 | \`apps/web                                                                      | admin/.env.example`注释约定；密钥仅后端 env 与 dsh`DSH\_HOME`（`infra/docker-compose.yml\`） |
| 2 禁止手改 api-client        | `packages/api-client/README.md` + 生成器 `scripts/gen-api-client.mjs`              |                                                                                 |
| 3 出口必过脱敏                 | `crates/sanitizer` + `apps/server/src/api/routes.rs::query` 与 `src/mcp.rs` 演示接法 |                                                                                 |
| 4 MCP 禁止 user\_id        | `crates/mcp-server/src/tool.rs::ToolSpec::new` 构造时强制校验                          |                                                                                 |
| 5 dsh 只绑回环               | `apps/server/src/config.rs::validate` 启动时拒绝非回环地址；compose 端口绑定 127.0.0.1         |                                                                                 |
| 6 禁止重建索引                 | `crates/retrieval` trait 注释 + 入库流水线只增量                                          |                                                                                 |
| 7 禁止原始 HTML              | `packages/ui` 注册表白名单 + `react/no-danger` lint + guards.test 全库扫描                |                                                                                 |
| 8 Rust 无 unsafe/裸 unwrap | workspace 级 `unsafe_code = "forbid"` + `clippy all = "deny"`                    |                                                                                 |
| 9 测试禁打真实 LLM             | `pnpm mock:llm`（`scripts/mock-llm.mjs`）；`LLM_BASE_URL` 默认指向 mock                |                                                                                 |
| 10 dsh 插件受信来源            | 运维约定，接入 dsh 插件前人工确认来源                                                           |                                                                                 |

## 7. 脚手架实现状态与 TODO

已落地：目录骨架、契约生成管线、生成式 UI 注册表、脱敏规则引擎、
图结构算法、MCP 工具注册/分派、健康检查与 OpenAPI 端点、mock 检索问答演示。

待实现（按依赖顺序）：

1. 认证（JWT/会话）与行级过滤的数据层落地。
2. 入库流水线 worker（MQ 消费、COS、OCR、切块）。
3. LightRAG HTTP 客户端接入（`crates/retrieval` 的 `LightragClient`）。
4. dsh 对接：stdio/SSE 传输 + agentic 循环编排。
5. 主动发现 cron 与 SSE 全链路。
6. infra：替换 dsh 占位镜像。
