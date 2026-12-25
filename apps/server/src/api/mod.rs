pub mod dto;
pub mod routes;

pub use routes::router;

use utoipa::OpenApi;

/// OpenAPI 文档（由 Rust 注解生成，是契约的唯一事实来源）。
#[derive(OpenApi)]
#[openapi(
    info(
        title = "个人知识库 Agent API",
        description = "资料入库、检索问答、主动发现等能力",
        version = "0.1.0",
    ),
    tags(
        (name = "系统", description = "健康检查与契约"),
        (name = "认证", description = "登录与会话"),
        (name = "入库", description = "资料入库流水线"),
        (name = "检索", description = "检索问答"),
        (name = "主动发现", description = "发现推送与反馈"),
    ),
    paths(
        routes::healthz,
        routes::openapi_json,
        routes::login,
        routes::me,
        routes::create_ingest,
        routes::list_ingest,
        routes::get_ingest,
        routes::query,
        routes::discoveries_stream,
        routes::discovery_feedback
    ),
    components(schemas(
        dto::HealthResponse,
        dto::LoginRequest,
        dto::TokenResponse,
        dto::MeResponse,
        dto::CreateIngestRequest,
        dto::IngestJob,
        dto::IngestStatus,
        dto::QueryRequest,
        dto::QueryResponse,
        dto::QueryMode,
        dto::SanitizedSource,
        dto::FeedbackRequest,
        crate::error::ErrorBody
    ))
)]
pub struct ApiDoc;

pub fn api_doc() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
}
