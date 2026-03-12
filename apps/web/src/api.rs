use dashboard_contracts::{DashboardEnvelope, DashboardState};
use gloo_net::http::Request;

pub async fn fetch_dashboard() -> Result<DashboardState, String> {
    Request::get("/api/dashboard")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .json::<DashboardState>()
        .await
        .map_err(|error| error.to_string())
}

pub async fn dispatch_dashboard_action(action: &str) -> Result<DashboardState, String> {
    let url = format!("/api/dashboard/actions/{action}");
    let response = Request::post(&url)
        .send()
        .await
        .map_err(|error| error.to_string())?;

    response
        .json::<DashboardEnvelope>()
        .await
        .map(|payload| payload.state)
        .map_err(|error| error.to_string())
}
