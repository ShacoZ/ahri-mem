//! 脱敏管道（禁区 3）：检索结果、推送文案、任何要进入 LLM 上下文的资料，
//! 离开系统前一律经 `Sanitizer` 处理。新增数据出口时必须接入本管道，禁止绕过。
#![forbid(unsafe_code)]

pub mod config;
pub mod error;
pub mod pipeline;

pub use config::{default_config, Rule, RuleKind, SanitizerConfig};
pub use error::SanitizerError;
pub use pipeline::{Hit, Sanitized, Sanitizer};
