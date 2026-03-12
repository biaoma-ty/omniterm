use dashboard_contracts::{DashboardEnvelope, DashboardState};

const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:8787";

pub fn fetch_dashboard() -> Result<DashboardState, String> {
    let url = format!("{}/api/dashboard", api_base_url());
    let response = ureq::get(&url).call().map_err(format_request_error)?;
    response
        .into_json::<DashboardState>()
        .map_err(|error| format!("Failed to decode dashboard payload: {error}"))
}

pub fn dispatch_dashboard_action(action: &str) -> Result<DashboardState, String> {
    let url = format!("{}/api/dashboard/actions/{action}", api_base_url());
    let response = ureq::post(&url).call().map_err(format_request_error)?;
    let envelope = response
        .into_json::<DashboardEnvelope>()
        .map_err(|error| format!("Failed to decode action response: {error}"))?;
    Ok(envelope.state)
}

fn api_base_url() -> String {
    std::env::var("OMNITERM_API_BASE_URL").unwrap_or_else(|_| DEFAULT_API_BASE_URL.into())
}

fn format_request_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(status, response) => {
            let body = response
                .into_string()
                .unwrap_or_else(|_| "Unable to read error body".into());
            format!("Request failed with status {status}: {body}")
        }
        ureq::Error::Transport(error) => format!("Transport error: {error}"),
    }
}
