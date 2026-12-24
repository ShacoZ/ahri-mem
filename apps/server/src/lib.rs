//! kb-server：认证、入库流水线、检索服务、MCP server、发现流水线。
//! 是系统唯一公网入口；dsh 只经回环地址访问（禁区 5）。
#![forbid(unsafe_code)]

pub mod api;
pub mod config;
pub mod error;
pub mod mcp;
pub mod pipelines;
pub mod state;
