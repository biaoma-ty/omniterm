use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use dashboard_contracts::{
    AgentApprovalPolicy, AgentExecutionPolicy, AgentProviderTestRequest, AgentProviderTestResult,
    AgentSessionApprovalRequest, AgentSessionEnvelope, AgentSessionInputRequest,
    AgentSessionProviderConfig, AgentSessionStatus, AgentSessionsEnvelope,
    CreateAgentSessionRequest, DashboardEnvelope, DashboardState, DashboardWorkspaceRequest,
    LspAnalysisStatus, LspDocumentAnalysisEnvelope, LspDocumentAnalysisRequest,
    LspDocumentPositionEnvelope, LspDocumentPositionRequest, LspServersEnvelope,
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

fn spawn_mock_http_server(path: &str, body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let address = listener.local_addr().expect("mock server address");
    let expected_path = path.to_string();
    let response_body = body.to_string();

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept mock request");
        let request = read_mock_http_request(&mut stream);
        assert!(
            request.contains(&format!(" {expected_path} HTTP/1.1"))
                || request.contains(&format!(" {expected_path} HTTP/1.0"))
        );

        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            response_body.len(),
            response_body
        );
        stream
            .write_all(response.as_bytes())
            .expect("write mock response");
        stream.flush().expect("flush mock response");
    });

    format!("http://{address}/v1")
}

fn read_mock_http_request(stream: &mut std::net::TcpStream) -> String {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 1024];
    let mut header_end = None;
    let mut content_length = 0_usize;

    loop {
        let bytes = stream.read(&mut chunk).expect("read mock request");
        if bytes == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..bytes]);

        if header_end.is_none() {
            if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
                let end = position + 4;
                header_end = Some(end);
                let headers = String::from_utf8_lossy(&buffer[..position]);
                content_length = headers
                    .lines()
                    .find_map(|line| {
                        let lower = line.to_ascii_lowercase();
                        lower
                            .strip_prefix("content-length:")
                            .and_then(|value| value.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
            }
        }

        if let Some(end) = header_end {
            if buffer.len() >= end + content_length {
                break;
            }
        }
    }

    String::from_utf8_lossy(&buffer).into_owned()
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
async fn dashboard_endpoints_round_trip_runtime_state() {
    let workspace = tempdir().expect("workspace");
    let target = workspace.path().join("target");
    std::fs::create_dir_all(&target).expect("target workspace");
    let app = omniterm_locald::build_runtime_test_app(Some(workspace.path().to_path_buf()));

    let dashboard_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/dashboard")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("dashboard response");
    assert_eq!(dashboard_response.status(), StatusCode::OK);

    let dashboard: DashboardState = response_json(dashboard_response).await;
    assert_eq!(
        dashboard.detail.workspace.repository.root,
        workspace
            .path()
            .canonicalize()
            .expect("canonical workspace")
            .display()
            .to_string()
    );

    let action_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/dashboard/actions/run-all-tests")
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .expect("dashboard action response");
    assert_eq!(action_response.status(), StatusCode::OK);

    let action_envelope: DashboardEnvelope = response_json(action_response).await;
    assert_eq!(
        action_envelope.state.detail.workspace.repository.root,
        workspace
            .path()
            .canonicalize()
            .expect("canonical workspace")
            .display()
            .to_string()
    );

    let switch_response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/dashboard/workspace")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&DashboardWorkspaceRequest {
                        root: target.display().to_string(),
                    })
                    .expect("workspace switch body"),
                ))
                .unwrap(),
        )
        .await
        .expect("workspace switch response");
    assert_eq!(switch_response.status(), StatusCode::OK);

    let switch_envelope: DashboardEnvelope = response_json(switch_response).await;
    assert_eq!(
        switch_envelope.state.detail.workspace.repository.root,
        target
            .canonicalize()
            .expect("canonical target workspace")
            .display()
            .to_string()
    );
}

#[tokio::test]
async fn agent_session_http_flow_round_trips_api_provider() {
    let app = omniterm_locald::build_test_app();
    let tempdir = tempdir().expect("tempdir");
    let base_url = spawn_mock_http_server(
        "/v1/chat/completions",
        r#"{"choices":[{"message":{"content":"Drafted response is ready."}}]}"#,
    );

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
                        prompt: String::new(),
                        title: None,
                        cwd: Some(tempdir.path().display().to_string()),
                        model: Some("gpt-test".into()),
                        provider_config: Some(AgentSessionProviderConfig {
                            command: None,
                            base_url: Some(base_url),
                            auth_env: Some("OMNITERM_TEST_TOKEN".into()),
                            api_key: Some("test-key".into()),
                        }),
                        execution_policy: None,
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
        .clone()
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

    let initial: AgentSessionEnvelope = response_json(input_response).await;
    assert_eq!(initial.session.id, created.session.id);

    let mut updated = initial;
    for _ in 0..80 {
        if updated.session.status == AgentSessionStatus::WaitingInput
            && updated
                .events
                .iter()
                .any(|event| event.text.as_deref() == Some("Drafted response is ready."))
        {
            break;
        }

        thread::sleep(Duration::from_millis(25));
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/agent/sessions/{}", created.session.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .expect("get updated session");
        updated = response_json(response).await;
    }

    assert!(updated.events.iter().any(|event| {
        event.role.as_deref() == Some("assistant")
            && event.text.as_deref() == Some("Drafted response is ready.")
    }));
}

#[tokio::test]
async fn agent_session_http_flow_requires_and_resolves_approval() {
    let app = omniterm_locald::build_test_app();
    let tempdir = tempdir().expect("tempdir");
    let base_url = spawn_mock_http_server(
        "/v1/chat/completions",
        r#"{"choices":[{"message":{"content":"Approved run completed."}}]}"#,
    );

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
                        prompt: String::new(),
                        title: None,
                        cwd: Some(tempdir.path().display().to_string()),
                        model: Some("gpt-test".into()),
                        provider_config: Some(AgentSessionProviderConfig {
                            command: None,
                            base_url: Some(base_url),
                            auth_env: Some("OMNITERM_TEST_TOKEN".into()),
                            api_key: Some("test-key".into()),
                        }),
                        execution_policy: Some(AgentExecutionPolicy {
                            approval_policy: AgentApprovalPolicy::Manual,
                            allow_local_cli: true,
                            allow_remote_api: true,
                        }),
                    })
                    .expect("create session body"),
                ))
                .unwrap(),
        )
        .await
        .expect("create session response");
    assert_eq!(create_response.status(), StatusCode::CREATED);
    let created: AgentSessionEnvelope = response_json(create_response).await;

    let input_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/agent/sessions/{}/input", created.session.id))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&AgentSessionInputRequest {
                        text: "Need approval".into(),
                    })
                    .expect("input body"),
                ))
                .unwrap(),
        )
        .await
        .expect("submit input response");
    assert_eq!(input_response.status(), StatusCode::OK);

    let awaiting: AgentSessionEnvelope = response_json(input_response).await;
    assert_eq!(
        awaiting.session.status,
        AgentSessionStatus::AwaitingApproval
    );
    assert_eq!(
        awaiting
            .session
            .pending_approval
            .as_ref()
            .map(|pending| pending.input.as_str()),
        Some("Need approval")
    );

    let approve_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/agent/sessions/{}/approve",
                    created.session.id
                ))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&AgentSessionApprovalRequest { approved: true })
                        .expect("approval body"),
                ))
                .unwrap(),
        )
        .await
        .expect("approve response");
    assert_eq!(approve_response.status(), StatusCode::OK);

    let mut updated: AgentSessionEnvelope = response_json(approve_response).await;
    for _ in 0..80 {
        if updated.session.status == AgentSessionStatus::WaitingInput
            && updated
                .events
                .iter()
                .any(|event| event.text.as_deref() == Some("Approved run completed."))
        {
            break;
        }

        thread::sleep(Duration::from_millis(25));
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/agent/sessions/{}", created.session.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .expect("get updated session");
        updated = response_json(response).await;
    }

    assert!(updated.session.pending_approval.is_none());
    assert!(updated.events.iter().any(|event| {
        event.role.as_deref() == Some("assistant")
            && event.text.as_deref() == Some("Approved run completed.")
    }));
}

#[tokio::test]
async fn agent_provider_test_endpoint_reports_connectivity() {
    let app = omniterm_locald::build_test_app();
    let base_url = spawn_mock_http_server("/v1/models", r#"{"data":[{"id":"gpt-test"}]}"#);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/agent/providers/test")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&AgentProviderTestRequest {
                        provider_id: "api-remote".into(),
                        model: Some("gpt-test".into()),
                        provider_config: Some(AgentSessionProviderConfig {
                            command: None,
                            base_url: Some(base_url),
                            auth_env: Some("OMNITERM_TEST_TOKEN".into()),
                            api_key: Some("test-key".into()),
                        }),
                    })
                    .expect("provider test body"),
                ))
                .unwrap(),
        )
        .await
        .expect("provider test response");
    assert_eq!(response.status(), StatusCode::OK);

    let result: AgentProviderTestResult = response_json(response).await;
    assert!(result.ok);
    assert!(result.summary.contains("/models"));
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

#[tokio::test]
async fn lsp_document_inspect_endpoint_returns_hover_and_locations_for_rust_file() {
    let app = omniterm_locald::build_test_app();
    let root = repo_root();
    let target = root.join("apps").join("desktop").join("src").join("app.rs");

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/lsp/documents/inspect")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&LspDocumentPositionRequest {
                        root: root.display().to_string(),
                        path: target.display().to_string(),
                        line: 865,
                        column: 46,
                    })
                    .expect("inspect body"),
                ))
                .unwrap(),
        )
        .await
        .expect("inspect response");
    assert_eq!(response.status(), StatusCode::OK);

    let envelope: LspDocumentPositionEnvelope = response_json(response).await;
    assert_eq!(envelope.insight.status, LspAnalysisStatus::Ready);
    assert_eq!(envelope.insight.server_id.as_deref(), Some("rust-analyzer"));
    assert_eq!(envelope.insight.path, target.display().to_string());
    assert_eq!(envelope.insight.line, 865);
    assert_eq!(envelope.insight.column, 46);
    assert!(envelope.insight.error.is_none());
}
