//! MCP server（stdio/SSE 均可接入 dsh）：工具注册、会话身份解析、JSON-RPC 分派。
//! 硬性约定（禁区 4）：工具签名禁止出现 user_id 参数——
//! 身份只能从会话绑定的服务端上下文解析，行级过滤写死在数据层。
//! 本 crate 在注册时强制校验：schema 中出现 user_id 直接报错。
#![forbid(unsafe_code)]

pub mod protocol;
pub mod session;
pub mod tool;

pub use protocol::{dispatch, JsonRpcError};
pub use session::ToolSession;
pub use tool::{McpError, Tool, ToolHandler, ToolRegistry, ToolSpec};
