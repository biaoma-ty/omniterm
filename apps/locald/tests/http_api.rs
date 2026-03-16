use std::path::{Path, PathBuf};

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use dashboard_contracts::{
    AgentSessionEnvelope, AgentSessionInputRequest, AgentSessionStatus, AgentSessionsEnvelope,
    CreateAgentSessionRequest, LspAnalysisStatus, LspDocumentAnalysisEnvelope,
    LspDocumentAnalysisRequest, LspServersEnvelope,
};
use tempfile::tempdir;
use tower::util::ServiceExt;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("repo root")
        .to_path_buf()
}

async fn response_json<T: serde::de::DeserializeOwned>(response: axum::response::Response) -> T {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json body")
}

#[tokio::test]
async fn health_and_lsp_servers_endpoints_return_ok() {
    let app = omniterm_locald::build_test_app();

    let health = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("health response");
    assert_eq!(health.status(), StatusCode::OK);

    let servers = app
        .oneshot(
            Request::builder()
                .uri("/api/lsp/servers")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("lsp servers response");
    assert_eq!(servers.status(), StatusCode::OK);

    let envelope: LspServersEnvelope = response_json(servers).await;
    assert!(envelope
        .servers
        .iter()
        .any(|server| server.id == "rust-analyzer"));
}

#[tokio::test]
async fn agent_session_http_flow_round_trips_api_provider() {
    let app = omniterm_locald::build_test_app();
    let tempdir = tempdir().expect("tempdir");

    let create_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/agent/sessions")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&CreateAgentSessionRequest {
                        provider_id: "api-remote".into(),
                        prompt: "Summarize the latest review feedback".into(),
                        title: None,
                        cwd: Some(tempdir.path().display().to_string()),
                        model: Some("gpt-test".into()),
                        provider_config: None,
                    })
                    .expect("create session body"),
                ))
                .unwrap(),
        )
        .await
        .expect("create session response");
    assert_eq!(create_response.status(), StatusCode::CREATED);

    let created: AgentSessionEnvelope = response_json(create_response).await;
    assert_eq!(created.session.status, AgentSessionStatus::WaitingInput);

    let list_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/agent/sessions")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list sessions response");
    assert_eq!(list_response.status(), StatusCode::OK);

    let sessions: AgentSessionsEnvelope = response_json(list_response).await;
    assert!(sessions
        .sessions
        .iter()
        .any(|session| session.id == created.session.id));

    let input_response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/agent/sessions/{}/input", created.session.id))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&AgentSessionInputRequest {
                        text: "Draft the response".into(),
                    })
                    .expect("input body"),
                ))
                .unwrap(),
        )
        .await
        .expect("submit input response");
    assert_eq!(input_response.status(), StatusCode::OK);

    let updated: AgentSessionEnvelope = response_json(input_response).await;
    assert_eq!(updated.session.id, created.session.id);
    assert!(updated.events.iter().any(|event| {
        event.role.as_deref() == Some("assistant")
            && event
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("Draft the response"))
    }));
}

#[tokio::test]
async fn lsp_document_analysis_endpoint_returns_real_symbols_for_rust_file() {
    let app = omniterm_locald::build_test_app();
    let root = repo_root();
    let target = root.join("apps").join("desktop").join("src").join("app.rs");

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/lsp/documents/analyze")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&LspDocumentAnalysisRequest {
                        root: root.display().to_string(),
                        path: target.display().to_string(),
                    })
                    .expect("analysis body"),
                ))
                .unwrap(),
        )
        .await
        .expect("analysis response");
    assert_eq!(response.status(), StatusCode::OK);

    let envelope: LspDocumentAnalysisEnvelope = response_json(response).await;
    assert_eq!(envelope.analysis.status, LspAnalysisStatus::Ready);
    assert_eq!(
        envelope.analysis.server_id.as_deref(),
        Some("rust-analyzer")
    );
    assert_eq!(envelope.analysis.path, target.display().to_string());
    assert!(envelope
        .analysis
        .symbols
        .iter()
        .any(|symbol| symbol.name == "NexusDesktopApp"));
}
