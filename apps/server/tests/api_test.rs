use axum::body::Body;
use axum::http::{Request, StatusCode};
use kb_server::config::Config;
use kb_server::state;
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

fn test_app() -> axum::Router {
    let state = Arc::new(state::build(Config::default()).expect("测试状态构建失败"));
    kb_server::api::router(state)
}

#[tokio::test]
async fn healthz_ok() {
    let response = test_app()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let json: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn openapi_json_contains_query_path() {
    let response = test_app()
        .oneshot(
            Request::builder()
                .uri("/api/openapi.json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let json: Value = serde_json::from_slice(&body).expect("json");
    assert!(json["openapi"].as_str().is_some());
    assert!(json["paths"].get("/api/v1/query").is_some());
}

#[tokio::test]
async fn query_demo_sanitizes_export() {
    let response = test_app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/query")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"question":"流水线 反馈","top_k":5}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let json: Value = serde_json::from_slice(&body).expect("json");
    let sources = json["sources"].as_array().expect("sources");
    let texts = sources
        .iter()
        .map(|source| source["text"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    // 种子数据含 alice@example.com，出库前必须已被脱敏（禁区 3）
    assert!(!texts.contains("alice@example.com"));
    assert!(texts.contains("[email]"));
}

#[tokio::test]
async fn fixture_matches_rust_contract() {
    // 一致性护栏：fixture 与 Rust 注解必须同步（见 docs/api-contract.md）。
    let doc_json: Value = serde_json::from_str(
        &kb_server::api::api_doc().to_json().expect("doc json"),
    )
    .expect("doc parse");
    let doc_paths = doc_json["paths"]
        .as_object()
        .expect("paths")
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    let fixture: Value =
        serde_json::from_str(include_str!("../openapi.json")).expect("fixture 不是合法 JSON");
    let fixture_paths = fixture["paths"]
        .as_object()
        .expect("fixture paths")
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    for path in &doc_paths {
        assert!(
            fixture_paths.contains(path),
            "fixture 缺少路径 {path}（先运行 cargo run -p kb-server --example gen-openapi）"
        );
    }
    assert_eq!(doc_paths.len(), fixture_paths.len());
}
