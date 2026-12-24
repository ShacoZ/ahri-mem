use crate::session::ToolSession;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum McpError {
    #[error("工具名为空")]
    EmptyName,
    #[error("工具 `{0}` 的 input_schema 必须是 JSON object")]
    InvalidSchema(String),
    #[error("工具 `{0}` 的 schema 禁止包含 user_id（身份只能从会话上下文解析，禁区 4）")]
    UserIdInSchema(String),
    #[error("工具 `{0}` 重复注册")]
    DuplicateTool(String),
    #[error("未知工具: {0}")]
    UnknownTool(String),
    #[error("未知方法: {0}")]
    UnknownMethod(String),
    #[error("请求不合法: {0}")]
    InvalidRequest(String),
    #[error("工具调用失败: {0}")]
    ToolCallFailed(String),
}

/// 工具签名：schema 由业务侧提供，本 crate 在注册时强制校验（禁止 user_id）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

impl ToolSpec {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
    ) -> Result<Self, McpError> {
        let name = name.into();
        if name.is_empty() {
            return Err(McpError::EmptyName);
        }
        let schema = input_schema
            .as_object()
            .ok_or_else(|| McpError::InvalidSchema(name.clone()))?;
        let has_user_id = schema
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|properties| properties.contains_key("user_id"));
        if has_user_id {
            return Err(McpError::UserIdInSchema(name));
        }
        Ok(Self {
            name,
            description: description.into(),
            input_schema,
        })
    }
}

/// 工具执行器：`session` 由服务端从会话上下文解析后注入。
#[async_trait]
pub trait ToolHandler: Send + Sync {
    async fn call(&self, session: &ToolSession, params: Value) -> Result<Value, McpError>;
}

pub struct Tool {
    pub spec: ToolSpec,
    pub handler: Box<dyn ToolHandler>,
}

#[derive(Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, Tool>,
}

impl ToolRegistry {
    pub fn register(&mut self, tool: Tool) -> Result<(), McpError> {
        let name = tool.spec.name.clone();
        if self.tools.contains_key(&name) {
            return Err(McpError::DuplicateTool(name));
        }
        self.tools.insert(name, tool);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Tool> {
        self.tools.get(name)
    }

    pub fn list(&self) -> Vec<&ToolSpec> {
        self.tools.values().map(|tool| &tool.spec).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

#[cfg(test)]
mod tests {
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

    fn echo_spec() -> ToolSpec {
        ToolSpec::new(
            "echo",
            "回显参数",
            json!({"type": "object", "properties": {"text": {"type": "string"}}}),
        )
        .unwrap()
    }

    #[test]
    fn rejects_user_id_in_schema() {
        let err = ToolSpec::new(
            "bad",
            "带 user_id 的工具",
            json!({"type": "object", "properties": {"user_id": {"type": "string"}}}),
        )
        .unwrap_err();
        assert!(matches!(err, McpError::UserIdInSchema(name) if name == "bad"));
    }

    #[test]
    fn rejects_duplicate_registration() {
        let mut registry = ToolRegistry::default();
        registry
            .register(Tool {
                spec: echo_spec(),
                handler: Box::new(EchoHandler),
            })
            .unwrap();
        let err = registry
            .register(Tool {
                spec: echo_spec(),
                handler: Box::new(EchoHandler),
            })
            .unwrap_err();
        assert!(matches!(err, McpError::DuplicateTool(name) if name == "echo"));
    }
}
