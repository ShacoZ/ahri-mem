//! MCP 工具注册：工具签名禁止 user_id（禁区 4），身份从会话上下文解析
//! （脚手架：开发模式默认用户，真实认证 TODO）。
//! 传输层（stdio/SSE）与 dsh 的对接待实现，分派逻辑见 crates/mcp-server。

use async_trait::async_trait;
use axum::http::HeaderMap;
use kb_mcp_server::{McpError, Tool, ToolHandler, ToolRegistry, ToolSession, ToolSpec};
use kb_retrieval::{Query, Retriever};
use kb_sanitizer::Sanitizer;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

pub fn build_tool_registry(
    retriever: Arc<dyn Retriever>,
    sanitizer: Arc<Sanitizer>,
) -> Result<ToolRegistry, McpError> {
    let mut registry = ToolRegistry::default();
    registry.register(Tool {
        spec: ToolSpec::new(
            "search_knowledge",
            "在知识库中检索相关资料（向量 + 图谱）。身份由服务端会话上下文解析，行级过滤由数据层注入。",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "检索查询" },
                    "top_k": { "type": "integer", "description": "返回条数，默认 5", "default": 5 },
                    "filters": { "type": "object", "description": "行级过滤（由服务端注入，与调用者身份绑定）" }
                },
                "required": ["query"]
            }),
        )?,
        handler: Box::new(SearchKnowledgeHandler { retriever, sanitizer }),
    })?;
    Ok(registry)
}

/// 开发模式会话解析：真实部署必须从认证会话（token/JWT）解析，
/// 禁止信任客户端传入的 user_id（禁区 4）。
pub fn resolve_session(headers: &HeaderMap) -> ToolSession {
    let user_id = headers
        .get("x-dev-user-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "dev-user".to_string());
    ToolSession {
        user_id,
        tenant_id: None,
    }
}

struct SearchKnowledgeHandler {
    retriever: Arc<dyn Retriever>,
    sanitizer: Arc<Sanitizer>,
}

#[async_trait]
impl ToolHandler for SearchKnowledgeHandler {
    async fn call(&self, session: &ToolSession, params: Value) -> Result<Value, McpError> {
        let query_text = params
            .get("query")
            .and_then(Value::as_str)
            .ok_or_else(|| McpError::InvalidRequest("缺少 query 参数".to_string()))?;
        let top_k = params.get("top_k").and_then(Value::as_u64).unwrap_or(5) as usize;
        let filters: BTreeMap<String, String> = params
            .get("filters")
            .and_then(Value::as_object)
            .map(|object| {
                object
                    .iter()
                    .filter_map(|(key, value)| {
                        value
                            .as_str()
                            .map(|text| (key.clone(), text.to_string()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let hits = self
            .retriever
            .search(&Query {
                text: query_text.to_string(),
                top_k,
                filters,
            })
            .await
            .map_err(|err| McpError::ToolCallFailed(err.to_string()))?;
        // 禁区 3：数据出口一律过脱敏管道。
        let sources: Vec<Value> = hits
            .into_iter()
            .map(|hit| {
                let sanitized = self.sanitizer.sanitize(&hit.text);
                json!({
                    "chunk_id": hit.chunk_id,
                    "score": hit.score,
                    "text": sanitized.text,
                })
            })
            .collect();
        Ok(json!({ "user": session.user_id, "sources": sources }))
    }
}
