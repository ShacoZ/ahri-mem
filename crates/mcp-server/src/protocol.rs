//! JSON-RPC 2.0 分派层（MCP 消息帧）：只做协议处理，传输（stdio/SSE）由宿主决定。
//! 通知（无 id）不产生响应。

use crate::session::ToolSession;
use crate::tool::{McpError, ToolRegistry};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const JSONRPC_VERSION: &str = "2.0";
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[serde(default)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

fn error_response(id: Option<Value>, code: i64, message: impl Into<String>) -> String {
    let response = JsonRpcResponse {
        jsonrpc: JSONRPC_VERSION,
        id,
        result: None,
        error: Some(JsonRpcError {
            code,
            message: message.into(),
        }),
    };
    serde_json::to_string(&response).unwrap_or_else(|_| "{}".to_string())
}

fn success_response(id: Option<Value>, result: Value) -> String {
    serde_json::to_string(&JsonRpcResponse {
        jsonrpc: JSONRPC_VERSION,
        id,
        result: Some(result),
        error: None,
    })
    .unwrap_or_else(|_| "{}".to_string())
}

fn error_code(err: &McpError) -> i64 {
    match err {
        McpError::UnknownMethod(_) => METHOD_NOT_FOUND,
        McpError::UnknownTool(_)
        | McpError::InvalidRequest(_)
        | McpError::InvalidSchema(_)
        | McpError::UserIdInSchema(_)
        | McpError::EmptyName => INVALID_PARAMS,
        McpError::ToolCallFailed(_) | McpError::DuplicateTool(_) => INTERNAL_ERROR,
    }
}

async fn handle_tool_call(
    registry: &ToolRegistry,
    session: &ToolSession,
    params: Option<&Value>,
) -> Result<Value, McpError> {
    let object = params.and_then(Value::as_object).ok_or_else(|| {
        McpError::InvalidRequest("tools/call 需要 { name, arguments } 参数对象".into())
    })?;
    let name = object
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| McpError::InvalidRequest("缺少工具名".into()))?;
    let arguments = object
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let tool = registry
        .get(name)
        .ok_or_else(|| McpError::UnknownTool(name.to_string()))?;
    tool.handler.call(session, arguments).await
}

/// 处理一条 JSON-RPC 消息；返回 None 表示无需响应（通知）。
pub async fn dispatch(
    registry: &ToolRegistry,
    session: &ToolSession,
    body: &str,
) -> Result<Option<String>, McpError> {
    let request: JsonRpcRequest = match serde_json::from_str(body) {
        Ok(request) => request,
        Err(err) => {
            return Ok(Some(error_response(
                None,
                PARSE_ERROR,
                format!("JSON 解析失败: {err}"),
            )));
        }
    };
    if request.jsonrpc.as_deref() != Some(JSONRPC_VERSION) {
        return Ok(Some(error_response(
            request.id.clone(),
            INVALID_REQUEST,
            "jsonrpc 必须为 2.0",
        )));
    }

    let result: Result<Value, McpError> = match request.method.as_str() {
        "tools/list" => {
            let tools: Vec<Value> = registry
                .list()
                .iter()
                .map(|spec| {
                    json!({
                        "name": spec.name,
                        "description": spec.description,
                        "inputSchema": spec.input_schema,
                    })
                })
                .collect();
            Ok(Value::Array(tools))
        }
        "tools/call" => handle_tool_call(registry, session, request.params.as_ref()).await,
        _ if request.id.is_none() => return Ok(None),
        other => Err(McpError::UnknownMethod(other.to_string())),
    };

    match result {
        Ok(value) => {
            if request.id.is_none() {
                return Ok(None);
            }
            Ok(Some(success_response(request.id, value)))
        }
        Err(err) => Ok(Some(error_response(
            request.id,
            error_code(&err),
            err.to_string(),
        ))),
    }
}

#[cfg(test)]
mod tests {
    use crate::protocol::dispatch;
    use crate::session::ToolSession;
    use crate::tool::{McpError, Tool, ToolHandler, ToolRegistry, ToolSpec};
    use async_trait::async_trait;
    use serde_json::{json, Value};

    struct EchoHandler;

    #[async_trait]
    impl ToolHandler for EchoHandler {
        async fn call(&self, _session: &ToolSession, params: Value) -> Result<Value, McpError> {
            Ok(json!({ "echo": params }))
        }
    }

    fn registry() -> ToolRegistry {
        let mut registry = ToolRegistry::default();
        registry
            .register(Tool {
                spec: ToolSpec::new(
                    "echo",
                    "回显",
                    json!({"type": "object", "properties": {"text": {"type": "string"}}}),
                )
                .unwrap(),
                handler: Box::new(EchoHandler),
            })
            .unwrap();
        registry
    }

    fn session() -> ToolSession {
        ToolSession {
            user_id: "dev-user".into(),
            tenant_id: None,
        }
    }

    #[tokio::test]
    async fn lists_tools() {
        let response = dispatch(&registry(), &session(), r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .await
            .unwrap()
            .unwrap();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(value["result"][0]["name"], "echo");
        assert!(value["error"].is_null());
    }

    #[tokio::test]
    async fn calls_tool() {
        let response = dispatch(
            &registry(),
            &session(),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hi"}}}"#,
        )
        .await
        .unwrap()
        .unwrap();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(value["result"]["echo"]["text"], "hi");
    }

    #[tokio::test]
    async fn unknown_tool_returns_error() {
        let response = dispatch(
            &registry(),
            &session(),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#,
        )
        .await
        .unwrap()
        .unwrap();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(value["error"]["code"], -32602);
    }

    #[tokio::test]
    async fn malformed_json_returns_parse_error() {
        let response = dispatch(&registry(), &session(), "not json")
            .await
            .unwrap()
            .unwrap();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(value["error"]["code"], -32700);
    }

    #[tokio::test]
    async fn notifications_get_no_response() {
        let response = dispatch(
            &registry(),
            &session(),
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        )
        .await
        .unwrap();
        assert!(response.is_none());
    }
}
