use crate::api::dto::{
    CreateIngestRequest, FeedbackRequest, HealthResponse, IngestJob, LoginRequest,
    MeResponse, QueryMode, QueryRequest, QueryResponse, SanitizedSource, TokenResponse,
};
use crate::error::{AppError, ErrorBody};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::Json;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;

/// 健康检查。
#[utoipa::path(get, path = "/healthz", responses((status = 200, description = "存活", body = HealthResponse)))]
pub async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// OpenAPI 契约 JSON。
#[utoipa::path(get, path = "/api/openapi.json", responses((status = 200, description = "OpenAPI 3.1 JSON", body = String)))]
pub async fn openapi_json() -> Result<axum::response::Response, AppError> {
    let json = crate::api::api_doc()
        .to_json()
        .map_err(|err| AppError::Internal(format!("序列化 OpenAPI 失败: {err}")))?;
    axum::response::Response::builder()
        .header("content-type", "application/json")
        .body(axum::body::Body::from(json))
        .map_err(|err| AppError::Internal(format!("构建响应失败: {err}")))
}

/// 登录（TODO：接入真实鉴权；密钥只存后端）。
#[utoipa::path(post, path = "/api/v1/auth/login", request_body = LoginRequest, responses((status = 200, description = "登录成功", body = TokenResponse), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn login(Json(_req): Json<LoginRequest>) -> Result<Json<TokenResponse>, AppError> {
    Err(AppError::NotImplemented("认证（TODO：接入真实鉴权，密钥只存后端）"))
}

/// 当前会话信息。
#[utoipa::path(get, path = "/api/v1/auth/me", responses((status = 200, description = "会话信息", body = MeResponse), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn me() -> Result<Json<MeResponse>, AppError> {
    Err(AppError::NotImplemented("会话解析（TODO）"))
}

/// 创建入库任务。
#[utoipa::path(post, path = "/api/v1/ingest", request_body = CreateIngestRequest, responses((status = 202, description = "已受理", body = IngestJob), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn create_ingest(
    Json(_req): Json<CreateIngestRequest>,
) -> Result<(axum::http::StatusCode, Json<IngestJob>), AppError> {
    Err(AppError::NotImplemented(
        "入库流水线（上传→COS→解析→切块→脱敏→建图，TODO）",
    ))
}

/// 入库任务列表。
#[utoipa::path(get, path = "/api/v1/ingest", responses((status = 200, description = "任务列表", body = Vec<IngestJob>), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn list_ingest() -> Result<Json<Vec<IngestJob>>, AppError> {
    Err(AppError::NotImplemented("入库任务列表（TODO）"))
}

/// 查询入库任务状态。
#[utoipa::path(get, path = "/api/v1/ingest/{ingest_id}", params(("ingest_id" = String, Path, description = "入库任务 ID")), responses((status = 200, description = "任务状态", body = IngestJob), (status = 404, description = "不存在", body = ErrorBody)))]
pub async fn get_ingest(Path(ingest_id): Path<String>) -> Result<Json<IngestJob>, AppError> {
    Err(AppError::NotFound(format!(
        "入库任务 {ingest_id} 不存在（流水线未接入）"
    )))
}

/// 检索问答（双轨：direct 直调 LLM；agentic 转 dsh 循环）。
/// 所有检索结果出库前必须过脱敏管道（禁区 3）。
#[utoipa::path(post, path = "/api/v1/query", request_body = QueryRequest, responses((status = 200, description = "检索结果（已脱敏）", body = QueryResponse), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn query(
    State(state): State<Arc<AppState>>,
    Json(req): Json<QueryRequest>,
) -> Result<Json<QueryResponse>, AppError> {
    let hits = state
        .retriever
        .search(&kb_retrieval::Query {
            text: req.question.clone(),
            top_k: req.top_k,
            filters: BTreeMap::new(),
        })
        .await
        .map_err(|err| AppError::Internal(format!("检索失败: {err}")))?;
    let mut sources = Vec::with_capacity(hits.len());
    for hit in hits {
        let sanitized = state.sanitizer.sanitize(&hit.text);
        sources.push(SanitizedSource {
            chunk_id: hit.chunk_id,
            score: hit.score,
            text: sanitized.text,
        });
    }
    let mode = if req.mode.as_deref() == Some("agentic") {
        QueryMode::Agentic
    } else {
        QueryMode::Direct
    };
    let source_count = sources.len();
    let answer = match mode {
        QueryMode::Direct => format!(
            "开发模式直答：命中 {source_count} 条资料（LLM 尚未接入，请先 `pnpm mock:llm`）"
        ),
        QueryMode::Agentic => {
            "开发模式：本问题将转 dsh agentic 循环（TODO：经 search_knowledge MCP 工具）".to_string()
        }
    };
    Ok(Json(QueryResponse {
        question: req.question,
        answer,
        mode,
        sources,
        sanitized: true,
    }))
}

/// SSE 事件流（禁区 3：推送文案出库前必须过脱敏管道）。
#[utoipa::path(get, path = "/api/v1/discoveries/stream", responses((status = 200, description = "SSE 事件流", content_type = "text/event-stream")))]
pub async fn discoveries_stream() -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let stream = futures_util::stream::once(async {
        Ok(Event::default().event("connected").data(
            "开发模式：主动发现流水线未接入（TODO：cron → graph-analysis → LLM 评审 → SSE 推送）",
        ))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

/// 主动发现反馈（回流到评审信号）。
#[utoipa::path(post, path = "/api/v1/discoveries/{discovery_id}/feedback", params(("discovery_id" = String, Path, description = "发现 ID")), request_body = FeedbackRequest, responses((status = 204, description = "已记录"), (status = 501, description = "未实现", body = ErrorBody)))]
pub async fn discovery_feedback(
    Path(discovery_id): Path<String>,
    Json(_req): Json<FeedbackRequest>,
) -> Result<axum::http::StatusCode, AppError> {
    Err(AppError::NotFound(format!(
        "发现 {discovery_id} 不存在（发现流水线未接入）"
    )))
}

/// 组装路由（唯一公网入口；CORS 待按部署收敛）。
pub fn router(state: Arc<AppState>) -> axum::Router {
    use axum::routing::{get, post};
    axum::Router::new()
        .route("/healthz", get(healthz))
        .route("/api/openapi.json", get(openapi_json))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/me", get(me))
        .route("/api/v1/ingest", post(create_ingest).get(list_ingest))
        .route("/api/v1/ingest/{ingest_id}", get(get_ingest))
        .route("/api/v1/query", post(query))
        .route("/api/v1/discoveries/stream", get(discoveries_stream))
        .route(
            "/api/v1/discoveries/{discovery_id}/feedback",
            post(discovery_feedback),
        )
        .with_state(state)
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(tower_http::cors::CorsLayer::permissive()) // TODO: 收敛为具体来源白名单
}
