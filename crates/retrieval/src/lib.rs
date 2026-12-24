//! LightRAG 检索封装：对外只暴露 `Retriever` trait，调用方不感知底层实现
//! （LightRAG server HTTP / mock）。禁区 6：禁止重建索引，只做增量插入。
#![forbid(unsafe_code)]

pub mod client;
pub mod types;

pub use client::{LightragClient, LightragConfig, MockRetriever};
pub use types::{Chunk, InsertOutcome, Query, RetrievalError, RetrievalHit};

use async_trait::async_trait;

/// 检索服务统一入口。
#[async_trait]
pub trait Retriever: Send + Sync {
    /// 增量插入一个 chunk（建图逐 chunk 调用 LLM，只允许增量，禁止重建）。
    async fn insert_chunk(&self, chunk: &Chunk) -> Result<InsertOutcome, RetrievalError>;

    /// 按查询检索 top-k 命中。结果在使用前必须过脱敏管道（禁区 3）。
    async fn search(&self, query: &Query) -> Result<Vec<RetrievalHit>, RetrievalError>;
}
