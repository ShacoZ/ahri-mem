use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MeResponse {
    pub user_id: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateIngestRequest {
    /// 资料来源描述（真实实现走 COS 预签名上传）。
    pub source: String,
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum IngestStatus {
    Pending,
    Parsing,
    Chunking,
    Sanitizing,
    Indexing,
    Done,
    Failed,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct IngestJob {
    pub id: String,
    pub status: IngestStatus,
    pub progress: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct QueryRequest {
    pub question: String,
    #[schema(default = 5)]
    pub top_k: usize,
    /// 复杂问题传 "agentic"，走 dsh agentic 循环；否则后端直调 LLM。
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMode {
    Direct,
    Agentic,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SanitizedSource {
    pub chunk_id: String,
    pub score: f32,
    /// 已过脱敏管道的文本（禁区 3）。
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct QueryResponse {
    pub question: String,
    pub answer: String,
    pub mode: QueryMode,
    pub sources: Vec<SanitizedSource>,
    /// 恒为 true：所有出库内容均经过脱敏管道。
    pub sanitized: bool,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FeedbackRequest {
    pub useful: bool,
}
