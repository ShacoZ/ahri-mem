pub mod dto;
pub mod routes;

pub use routes::router;

use utoipa::OpenApi;

/// OpenAPI 文档（由 Rust 注解生成，是契约的唯一事实来源）。
#[derive(OpenApi)]
#[openapi(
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
