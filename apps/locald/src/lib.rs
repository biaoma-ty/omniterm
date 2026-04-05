mod agent;
mod lsp;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use agent::AgentService;
use axum::extract::{Path, Query, State};
use axum::http::{Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashboard_contracts::{
    AgentEventsEnvelope, AgentProviderTestRequest, AgentProviderTestResult, AgentProvidersEnvelope,
    AgentSessionApprovalRequest, AgentSessionEnvelope, AgentSessionInputRequest,
    AgentSessionsEnvelope, CreateAgentSessionRequest, DashboardEnvelope, DashboardState,
    DashboardWorkspaceRequest, LspDocumentAnalysisEnvelope, LspDocumentAnalysisRequest,
    LspDocumentPositionEnvelope, LspDocumentPositionRequest, LspServersEnvelope,
};
use dashboard_runtime::{DashboardAction, RuntimeStore};
use lsp::LspService;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

#[derive(Clone)]
struct AppState {
    runtime: Option<Arc<RwLock<RuntimeStore>>>,
    agent_service: AgentService,
    lsp_service: LspService,
}

impl AppState {
    fn new() -> Self {
        Self::with_runtime_root(None)
    }

    fn with_runtime_root(workspace_root: Option<PathBuf>) -> Self {
        Self {
            runtime: Some(Arc::new(RwLock::new(RuntimeStore::with_workspace_root(
                workspace_root,
            )))),
            agent_service: AgentService::new(),
            lsp_service: LspService::new(),
        }
    }

    fn api_only() -> Self {
        Self {
            runtime: None,
            agent_service: AgentService::new(),
            lsp_service: LspService::new(),
        }
    }
}

#[derive(serde::Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

#[derive(serde::Serialize)]
struct ErrorResponse {
    message: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentEventsQuery {
    since: Option<u64>,
}

fn base_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/api/agent/providers", get(list_agent_providers))
        .route("/api/agent/providers/test", post(test_agent_provider))
        .route(
            "/api/agent/sessions",
            get(list_agent_sessions).post(create_agent_session),
        )
        .route("/api/agent/sessions/{session_id}", get(get_agent_session))
        .route(
            "/api/agent/sessions/{session_id}/events",
            get(get_agent_session_events),
        )
        .route(
            "/api/agent/sessions/{session_id}/input",
            post(submit_agent_session_input),
        )
        .route(
            "/api/agent/sessions/{session_id}/approve",
            post(resolve_agent_session_approval),
        )
        .route(
            "/api/agent/sessions/{session_id}/cancel",
            post(cancel_agent_session),
        )
        .route("/api/lsp/servers", get(list_lsp_servers))
        .route("/api/lsp/documents/analyze", post(analyze_lsp_document))
        .route(
            "/api/lsp/documents/inspect",
            post(inspect_lsp_document_position),
        )
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods([Method::GET, Method::POST]),
        )
}

pub fn build_app() -> Router {
    base_router()
        .route("/api/dashboard", get(get_dashboard))
        .route("/api/dashboard/actions/{action}", post(dispatch_action))
        .route("/api/dashboard/workspace", post(set_dashboard_workspace))
        .with_state(AppState::new())
}

pub fn build_test_app() -> Router {
    base_router().with_state(AppState::api_only())
}

pub fn build_runtime_test_app(workspace_root: Option<PathBuf>) -> Router {
    base_router()
        .route("/api/dashboard", get(get_dashboard))
        .route("/api/dashboard/actions/{action}", post(dispatch_action))
        .route("/api/dashboard/workspace", post(set_dashboard_workspace))
        .with_state(AppState::with_runtime_root(workspace_root))
}

pub async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "omniterm_locald=info,tower_http=info".into()),
        )
        .init();

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8787);
    let address: SocketAddr = format!("{host}:{port}").parse()?;
    let listener = tokio::net::TcpListener::bind(address).await?;

    info!(
        "omniterm-locald listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, build_app()).await?;
    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "omniterm-locald",
    })
}

async fn get_dashboard(
    State(state): State<AppState>,
) -> Result<Json<DashboardState>, (StatusCode, Json<ErrorResponse>)> {
    let runtime = state
        .runtime
        .as_ref()
        .ok_or_else(|| internal_error("Dashboard runtime is not available.".into()))?;
    let dashboard = runtime
        .read()
        .map_err(|_| internal_error("Dashboard state lock poisoned.".into()))?
        .snapshot();
    Ok(Json(dashboard))
}

async fn dispatch_action(
    State(state): State<AppState>,
    Path(action): Path<String>,
) -> Result<Json<DashboardEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let action = DashboardAction::from_path(&action).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                message: format!("Unknown dashboard action: {action}"),
            }),
        )
    })?;

    let runtime = state
        .runtime
        .as_ref()
        .ok_or_else(|| internal_error("Dashboard runtime is not available.".into()))?;
    let next = runtime
        .write()
        .map_err(|_| internal_error("Dashboard state lock poisoned.".into()))?
        .dispatch(action);

    Ok(Json(DashboardEnvelope { state: next }))
}

async fn set_dashboard_workspace(
    State(state): State<AppState>,
    Json(request): Json<DashboardWorkspaceRequest>,
) -> Result<Json<DashboardEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let runtime = state
        .runtime
        .as_ref()
        .ok_or_else(|| internal_error("Dashboard runtime is not available.".into()))?;
    let next = runtime
        .write()
        .map_err(|_| internal_error("Dashboard state lock poisoned.".into()))?
        .set_workspace_root(request.root)
        .map_err(invalid_request)?;

    Ok(Json(DashboardEnvelope { state: next }))
}

async fn list_agent_providers(State(state): State<AppState>) -> Json<AgentProvidersEnvelope> {
    Json(state.agent_service.list_providers())
}

async fn test_agent_provider(
    State(state): State<AppState>,
    Json(request): Json<AgentProviderTestRequest>,
) -> Result<Json<AgentProviderTestResult>, (StatusCode, Json<ErrorResponse>)> {
    let result = state
        .agent_service
        .test_provider(request)
        .map_err(invalid_request)?;

    Ok(Json(result))
}

async fn list_agent_sessions(
    State(state): State<AppState>,
) -> Result<Json<AgentSessionsEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .list_sessions()
        .map_err(internal_error)?;
    Ok(Json(envelope))
}

async fn create_agent_session(
    State(state): State<AppState>,
    Json(request): Json<CreateAgentSessionRequest>,
) -> Result<(StatusCode, Json<AgentSessionEnvelope>), (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .create_session(request)
        .map_err(invalid_request)?;

    Ok((StatusCode::CREATED, Json(envelope)))
}

async fn get_agent_session(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<AgentSessionEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .get_session(&session_id)
        .map_err(not_found)?;

    Ok(Json(envelope))
}

async fn get_agent_session_events(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Query(query): Query<AgentEventsQuery>,
) -> Result<Json<AgentEventsEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .get_events(&session_id, query.since)
        .map_err(not_found)?;

    Ok(Json(envelope))
}

async fn submit_agent_session_input(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(input): Json<AgentSessionInputRequest>,
) -> Result<Json<AgentSessionEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .submit_input(&session_id, input)
        .map_err(invalid_request)?;

    Ok(Json(envelope))
}

async fn cancel_agent_session(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<AgentSessionEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .cancel_session(&session_id)
        .map_err(not_found)?;

    Ok(Json(envelope))
}

async fn resolve_agent_session_approval(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(request): Json<AgentSessionApprovalRequest>,
) -> Result<Json<AgentSessionEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let envelope = state
        .agent_service
        .resolve_approval(&session_id, request)
        .map_err(invalid_request)?;

    Ok(Json(envelope))
}

async fn list_lsp_servers(State(state): State<AppState>) -> Json<LspServersEnvelope> {
    Json(state.lsp_service.list_servers())
}

async fn analyze_lsp_document(
    State(state): State<AppState>,
    Json(request): Json<LspDocumentAnalysisRequest>,
) -> Result<Json<LspDocumentAnalysisEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let service = state.lsp_service;
    let envelope = tokio::task::spawn_blocking(move || service.analyze_document(request))
        .await
        .map_err(|error| internal_error(format!("Failed to join LSP analysis task: {error}")))?;

    Ok(Json(envelope))
}

async fn inspect_lsp_document_position(
    State(state): State<AppState>,
    Json(request): Json<LspDocumentPositionRequest>,
) -> Result<Json<LspDocumentPositionEnvelope>, (StatusCode, Json<ErrorResponse>)> {
    let service = state.lsp_service;
    let envelope = tokio::task::spawn_blocking(move || service.inspect_document_position(request))
        .await
        .map_err(|error| internal_error(format!("Failed to join LSP inspect task: {error}")))?;

    Ok(Json(envelope))
}

fn invalid_request(message: String) -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::BAD_REQUEST, Json(ErrorResponse { message }))
}

fn not_found(message: String) -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::NOT_FOUND, Json(ErrorResponse { message }))
}

fn internal_error(message: String) -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse { message }),
    )
}
