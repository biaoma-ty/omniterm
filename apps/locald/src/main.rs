use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

use axum::extract::{Path, State};
use axum::http::{Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashboard_contracts::{DashboardEnvelope, DashboardState};
use dashboard_runtime::{DashboardAction, RuntimeStore};
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

#[derive(Clone)]
struct AppState {
    runtime: Arc<RwLock<RuntimeStore>>,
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "omniterm_locald=info,tower_http=info".into()),
        )
        .init();

    let state = AppState {
        runtime: Arc::new(RwLock::new(RuntimeStore::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/dashboard", get(get_dashboard))
        .route("/api/dashboard/actions/{action}", post(dispatch_action))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods([Method::GET, Method::POST]),
        )
        .with_state(state);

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
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "omniterm-locald",
    })
}

async fn get_dashboard(State(state): State<AppState>) -> Json<DashboardState> {
    let dashboard = state
        .runtime
        .read()
        .expect("dashboard state lock poisoned")
        .snapshot();
    Json(dashboard)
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

    let next = state
        .runtime
        .write()
        .expect("dashboard state lock poisoned")
        .dispatch(action);

    Ok(Json(DashboardEnvelope { state: next }))
}
