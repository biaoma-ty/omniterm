use std::env;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use dashboard_contracts::{
    AgentEventsEnvelope, AgentProviderTestRequest, AgentProviderTestResult, AgentProvidersEnvelope,
    AgentSessionApprovalRequest, AgentSessionEnvelope, AgentSessionInputRequest,
    AgentSessionsEnvelope, CreateAgentSessionRequest, DashboardEnvelope, DashboardState,
    DashboardWorkspaceRequest, LspDocumentAnalysisEnvelope, LspDocumentAnalysisRequest,
    LspDocumentPositionEnvelope, LspDocumentPositionRequest, LspServersEnvelope,
};
use serde::{de::DeserializeOwned, Serialize};

const DEFAULT_LOCALD_URL: &str = "http://127.0.0.1:8787";
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

pub enum LocaldResponse {
    Health(Result<(), String>),
    Dashboard(Result<DashboardState, String>),
    DashboardAction(String, Result<DashboardState, String>),
    DashboardWorkspace(String, Result<DashboardState, String>),
    Providers(Result<AgentProvidersEnvelope, String>),
    ProviderTest(Result<AgentProviderTestResult, String>),
    Sessions(Result<AgentSessionsEnvelope, String>),
    Session(Result<AgentSessionEnvelope, String>),
    Events(Result<AgentEventsEnvelope, String>),
    LspServers(Result<LspServersEnvelope, String>),
    LspAnalysis(Result<LspDocumentAnalysisEnvelope, String>),
    LspInsight(Result<LspDocumentPositionEnvelope, String>),
}

pub struct LocaldBridge {
    base_url: String,
    custom_url: bool,
    response_tx: Sender<LocaldResponse>,
    response_rx: Receiver<LocaldResponse>,
    child: Option<Child>,
    started_by_app: bool,
}

impl LocaldBridge {
    pub fn new() -> Self {
        let base_url =
            env::var("OMNITERM_LOCALD_URL").unwrap_or_else(|_| DEFAULT_LOCALD_URL.into());
        let custom_url = env::var_os("OMNITERM_LOCALD_URL").is_some();
        let (response_tx, response_rx) = mpsc::channel();

        Self {
            base_url,
            custom_url,
            response_tx,
            response_rx,
            child: None,
            started_by_app: false,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn is_custom_url(&self) -> bool {
        self.custom_url
    }

    pub fn started_by_app(&self) -> bool {
        self.started_by_app
    }

    pub fn try_recv(&self) -> Option<LocaldResponse> {
        self.response_rx.try_recv().ok()
    }

    pub fn ensure_started(&mut self) -> Result<bool, String> {
        if self.custom_url {
            return Ok(false);
        }

        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(None) => return Ok(false),
                Ok(Some(_)) => {
                    self.child = None;
                    self.started_by_app = false;
                }
                Err(error) => {
                    self.child = None;
                    self.started_by_app = false;
                    return Err(format!("Failed to inspect locald child process: {error}"));
                }
            }
        }

        let launch = resolve_locald_launch()?;
        let mut command = Command::new(&launch.program);
        command
            .args(&launch.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if let Some(cwd) = &launch.cwd {
            command.current_dir(cwd);
        }

        if let Some(port) = port_from_url(&self.base_url) {
            command.env("PORT", port.to_string());
        }

        let child = command.spawn().map_err(|error| {
            format!(
                "Failed to launch locald using `{}`: {error}",
                launch.display()
            )
        })?;

        self.child = Some(child);
        self.started_by_app = true;
        Ok(true)
    }

    pub fn request_health(&self) {
        let sender = self.response_tx.clone();
        let url = format!("{}/health", self.base_url);
        thread::spawn(move || {
            let result = http_get::<HealthEnvelope>(&url).map(|_| ());
            let _ = sender.send(LocaldResponse::Health(result));
        });
    }

    pub fn request_dashboard(&self) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/dashboard", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Dashboard(http_get(&url)));
        });
    }

    pub fn dispatch_dashboard_action(&self, action: &str) {
        let sender = self.response_tx.clone();
        let action_name = action.to_string();
        let url = format!("{}/api/dashboard/actions/{action}", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::DashboardAction(
                action_name,
                http_post_json::<_, DashboardEnvelope>(&url, &EmptyBody {})
                    .map(|envelope| envelope.state),
            ));
        });
    }

    pub fn switch_dashboard_workspace(&self, root: &str) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/dashboard/workspace", self.base_url);
        let request = DashboardWorkspaceRequest { root: root.into() };
        let requested_root = request.root.clone();
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::DashboardWorkspace(
                requested_root,
                http_post_json::<_, DashboardEnvelope>(&url, &request)
                    .map(|envelope| envelope.state),
            ));
        });
    }

    pub fn request_providers(&self) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/providers", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Providers(http_get(&url)));
        });
    }

    pub fn test_provider(&self, request: AgentProviderTestRequest) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/providers/test", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::ProviderTest(http_post_json(&url, &request)));
        });
    }

    pub fn request_sessions(&self) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Sessions(http_get(&url)));
        });
    }

    pub fn request_session(&self, session_id: &str) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions/{session_id}", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Session(http_get(&url)));
        });
    }

    pub fn create_session(&self, request: CreateAgentSessionRequest) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Session(http_post_json(&url, &request)));
        });
    }

    pub fn send_input(&self, session_id: &str, request: AgentSessionInputRequest) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions/{session_id}/input", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Session(http_post_json(&url, &request)));
        });
    }

    pub fn cancel_session(&self, session_id: &str) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions/{session_id}/cancel", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Session(http_post_json(&url, &EmptyBody {})));
        });
    }

    pub fn resolve_session_approval(&self, session_id: &str, approved: bool) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/agent/sessions/{session_id}/approve", self.base_url);
        let request = AgentSessionApprovalRequest { approved };
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Session(http_post_json(&url, &request)));
        });
    }

    pub fn request_events(&self, session_id: &str, since: u64) {
        let sender = self.response_tx.clone();
        let url = format!(
            "{}/api/agent/sessions/{session_id}/events?since={since}",
            self.base_url
        );
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::Events(http_get(&url)));
        });
    }

    pub fn request_lsp_servers(&self) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/lsp/servers", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::LspServers(http_get(&url)));
        });
    }

    pub fn request_lsp_analysis(&self, request: LspDocumentAnalysisRequest) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/lsp/documents/analyze", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::LspAnalysis(http_post_json(&url, &request)));
        });
    }

    pub fn request_lsp_insight(&self, request: LspDocumentPositionRequest) {
        let sender = self.response_tx.clone();
        let url = format!("{}/api/lsp/documents/inspect", self.base_url);
        thread::spawn(move || {
            let _ = sender.send(LocaldResponse::LspInsight(http_post_json(&url, &request)));
        });
    }
}

impl Drop for LocaldBridge {
    fn drop(&mut self) {
        if self.started_by_app {
            if let Some(child) = self.child.as_mut() {
                let _ = child.kill();
            }
        }
    }
}

#[derive(serde::Deserialize)]
struct HealthEnvelope {}

#[derive(Serialize)]
struct EmptyBody {}

struct LaunchSpec {
    program: String,
    args: Vec<String>,
    cwd: Option<PathBuf>,
}

impl LaunchSpec {
    fn display(&self) -> String {
        if self.args.is_empty() {
            self.program.clone()
        } else {
            format!("{} {}", self.program, self.args.join(" "))
        }
    }
}

fn resolve_locald_launch() -> Result<LaunchSpec, String> {
    if let Ok(path) = env::var("OMNITERM_LOCALD_BIN") {
        return Ok(LaunchSpec {
            program: path,
            args: Vec::new(),
            cwd: None,
        });
    }

    if let Ok(current_exe) = env::current_exe() {
        let sibling = current_exe.with_file_name("omniterm-locald");
        if sibling.is_file() {
            return Ok(LaunchSpec {
                program: sibling.display().to_string(),
                args: Vec::new(),
                cwd: None,
            });
        }
    }

    if let Ok(cwd) = env::current_dir() {
        let debug_binary = cwd.join("target").join("debug").join("omniterm-locald");
        if debug_binary.is_file() {
            return Ok(LaunchSpec {
                program: debug_binary.display().to_string(),
                args: Vec::new(),
                cwd: None,
            });
        }

        let release_binary = cwd.join("target").join("release").join("omniterm-locald");
        if release_binary.is_file() {
            return Ok(LaunchSpec {
                program: release_binary.display().to_string(),
                args: Vec::new(),
                cwd: None,
            });
        }
    }

    if let Some(program) = resolve_executable("omniterm-locald") {
        return Ok(LaunchSpec {
            program: program.display().to_string(),
            args: Vec::new(),
            cwd: None,
        });
    }

    if let Some(program) = resolve_executable("cargo") {
        return Ok(LaunchSpec {
            program: program.display().to_string(),
            args: vec!["run".into(), "-p".into(), "omniterm-locald".into()],
            cwd: env::current_dir().ok(),
        });
    }

    Err(
        "Unable to find `omniterm-locald`. Build it first or set OMNITERM_LOCALD_BIN / OMNITERM_LOCALD_URL."
            .into(),
    )
}

fn port_from_url(base_url: &str) -> Option<u16> {
    let without_scheme = base_url
        .strip_prefix("http://")
        .or_else(|| base_url.strip_prefix("https://"))?;
    let host_port = without_scheme.split('/').next()?;
    let (_, port) = host_port.rsplit_once(':')?;
    port.parse().ok()
}

fn http_get<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let response = ureq::get(url)
        .timeout(HTTP_TIMEOUT)
        .call()
        .map_err(format_http_error)?;
    response
        .into_json()
        .map_err(|error| format!("Failed to decode response from {url}: {error}"))
}

fn http_post_json<B: Serialize, T: DeserializeOwned>(url: &str, body: &B) -> Result<T, String> {
    let response = ureq::post(url)
        .timeout(HTTP_TIMEOUT)
        .send_json(body)
        .map_err(format_http_error)?;
    response
        .into_json()
        .map_err(|error| format!("Failed to decode response from {url}: {error}"))
}

fn format_http_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(status, response) => {
            let body = response
                .into_string()
                .unwrap_or_else(|_| String::from("unable to read error body"));
            format!("HTTP {status}: {body}")
        }
        ureq::Error::Transport(error) => error.to_string(),
    }
}

fn resolve_executable(program: &str) -> Option<PathBuf> {
    if program.contains(std::path::MAIN_SEPARATOR) {
        let path = PathBuf::from(program);
        return path.is_file().then_some(path);
    }

    let path_var = env::var_os("PATH")?;
    env::split_paths(&path_var)
        .map(|entry| entry.join(program))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    path.is_file()
}
