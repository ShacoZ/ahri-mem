use crate::config::Config;
use crate::error::AppError;
use crate::mcp::build_tool_registry;
use kb_mcp_server::ToolRegistry;
use kb_retrieval::{MockRetriever, Retriever};
use kb_sanitizer::{default_config, Sanitizer};
use std::sync::Arc;

/// 全局共享状态。
pub struct AppState {
    pub config: Config,
    pub retriever: Arc<dyn Retriever>,
    /// 数据出口统一脱敏管道（禁区 3）。
    pub sanitizer: Arc<Sanitizer>,
    /// MCP 工具注册表（禁区 4：签名无 user_id）。
    pub tools: Arc<ToolRegistry>,
}

pub fn build(config: Config) -> Result<AppState, AppError> {
    let retriever: Arc<dyn Retriever> = Arc::new(MockRetriever::with_seed_chunks());
    let sanitizer = Arc::new(
        Sanitizer::new(default_config()).map_err(|err| AppError::Config(err.to_string()))?,
    );
    let tools = Arc::new(
        build_tool_registry(Arc::clone(&retriever), Arc::clone(&sanitizer))
            .map_err(|err| AppError::Config(err.to_string()))?,
    );
    Ok(AppState {
        config,
        retriever,
        sanitizer,
        tools,
    })
}
