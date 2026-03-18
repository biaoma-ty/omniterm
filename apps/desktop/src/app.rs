use std::collections::{BTreeSet, HashMap};
use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::locald::{LocaldBridge, LocaldResponse};
use crate::settings::{AgentSettings, AgentSettingsStore};
use crate::workspaces::{RecentWorkspaces, WorkspaceEntry};
use dashboard_contracts::{
    AgentApprovalPolicy, AgentEvent, AgentEventKind, AgentExecutionPolicy, AgentProvider,
    AgentProviderKind, AgentProviderTestRequest, AgentProviderTestResult, AgentSession,
    AgentSessionInputRequest, AgentSessionProviderConfig, AgentSessionStatus, CodeLine,
    CoverageAnalysisItem, CoverageFile, CoverageSummary, CreateAgentSessionRequest,
    DashboardConnection, DashboardState, DashboardTask, DashboardTest, DebugSession,
    DetailPanelState, LspAnalysisStatus, LspDiagnostic, LspDiagnosticSeverity, LspDocumentAnalysis,
    LspDocumentAnalysisRequest, LspDocumentPositionInsight, LspDocumentPositionRequest,
    LspDocumentSymbol, LspHoverContent, LspLocation, LspServerInfo, PipelineStep, ReviewItem,
    TaskLiveMetric, TaskTestSnapshot, TestCodeLine, WorkspaceBranch, WorkspaceIssue,
    WorkspaceMilestone, WorkspacePullRequest,
};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Button, CentralPanel, Color32, Context, DragValue, FontFamily,
    FontId, Frame, Id, Layout, Margin, Pos2, Rect, RichText, Rounding, ScrollArea, Sense,
    SidePanel, Stroke, TextEdit, TopBottomPanel, Ui, Vec2, ViewportCommand,
};
use rfd::FileDialog;

use dashboard_runtime::create_dashboard_state;

const BG: Color32 = Color32::from_rgb(0x07, 0x07, 0x0b);
const SURFACE: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x12);
const CARD: Color32 = Color32::from_rgb(0x0e, 0x0e, 0x19);
const ELEVATED: Color32 = Color32::from_rgb(0x13, 0x13, 0x20);
const BORDER: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x30);
const BORDER_LIT: Color32 = Color32::from_rgb(0x28, 0x28, 0x4a);
const TEXT: Color32 = Color32::from_rgb(0xec, 0xe9, 0xf8);
const SOFT: Color32 = Color32::from_rgb(0xb8, 0xb4, 0xd0);
const MUTED: Color32 = Color32::from_rgb(0x7a, 0x76, 0x9a);
const DIM: Color32 = Color32::from_rgb(0x44, 0x40, 0x5e);
const GHOST: Color32 = Color32::from_rgb(0x2a, 0x27, 0x44);
const CYAN: Color32 = Color32::from_rgb(0x00, 0xf0, 0xd0);
const VIOLET: Color32 = Color32::from_rgb(0x8e, 0x78, 0xff);
const ORANGE: Color32 = Color32::from_rgb(0xf0, 0x98, 0x40);
const ROSE: Color32 = Color32::from_rgb(0xf0, 0x60, 0x7a);
const LIME: Color32 = Color32::from_rgb(0x7a, 0xe8, 0x58);
const BLUE: Color32 = Color32::from_rgb(0x58, 0xa8, 0xf8);
const GOLD: Color32 = Color32::from_rgb(0xe8, 0xc0, 0x40);
const PINK: Color32 = Color32::from_rgb(0xe8, 0x70, 0xc8);

const CANVAS_SIZE: Vec2 = Vec2::new(1500.0, 680.0);

pub fn launch() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1560.0, 960.0])
            .with_min_inner_size([1280.0, 780.0])
            .with_decorations(false)
            .with_resizable(true)
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_titlebar_buttons_shown(false),
        ..Default::default()
    };

    eframe::run_native(
        "OmniTerm Nexus",
        options,
        Box::new(|cc| Box::new(NexusDesktopApp::new(cc))),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DetailTab {
    Code,
    Tests,
    Debug,
    Coverage,
    Review,
    Workspace,
    CiCd,
}

#[derive(Clone)]
enum AgentConnectionState {
    Checking,
    Starting,
    Ready,
    Error(String),
}

struct AgentPanelState {
    connection: AgentConnectionState,
    providers: Vec<AgentProvider>,
    selected_provider_id: Option<String>,
    provider_test_in_flight: bool,
    provider_test_result: Option<AgentProviderTestResult>,
    pending_session_input: Option<String>,
    bootstrap_session_input: Option<String>,
    session: Option<AgentSession>,
    events: Vec<AgentEvent>,
    next_event_cursor: u64,
    health_in_flight: bool,
    providers_in_flight: bool,
    sessions_in_flight: bool,
    session_in_flight: bool,
    events_in_flight: bool,
    startup_attempted: bool,
    startup_started_at: Option<Instant>,
    restored_session: bool,
    last_health_check: Option<Instant>,
    last_events_poll: Option<Instant>,
}

impl Default for AgentPanelState {
    fn default() -> Self {
        Self {
            connection: AgentConnectionState::Checking,
            providers: Vec::new(),
            selected_provider_id: None,
            provider_test_in_flight: false,
            provider_test_result: None,
            pending_session_input: None,
            bootstrap_session_input: None,
            session: None,
            events: Vec::new(),
            next_event_cursor: 0,
            health_in_flight: false,
            providers_in_flight: false,
            sessions_in_flight: false,
            session_in_flight: false,
            events_in_flight: false,
            startup_attempted: false,
            startup_started_at: None,
            restored_session: false,
            last_health_check: None,
            last_events_poll: None,
        }
    }
}

#[derive(Default)]
struct CodeIntelligenceState {
    servers: Vec<LspServerInfo>,
    analysis: Option<LspDocumentAnalysis>,
    insight: Option<LspDocumentPositionInsight>,
    analysis_target: Option<String>,
    insight_target: Option<String>,
    focus_line: Option<u32>,
    servers_in_flight: bool,
    analysis_in_flight: bool,
    insight_in_flight: bool,
}

pub struct NexusDesktopApp {
    locald: LocaldBridge,
    agent_settings_store: AgentSettingsStore,
    agent_settings: AgentSettings,
    recent_workspaces: RecentWorkspaces,
    dashboard: DashboardState,
    dashboard_in_flight: bool,
    dashboard_loaded: bool,
    selected_id: Option<String>,
    input_text: String,
    error: Option<String>,
    active_tab: DetailTab,
    expanded_test: Option<u16>,
    breakpoints: BTreeSet<u16>,
    elapsed_anchor: Option<(u16, Instant)>,
    agent: AgentPanelState,
    code_intel: CodeIntelligenceState,
}

impl NexusDesktopApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);

        let dashboard = create_dashboard_state();
        let agent_settings_store = AgentSettingsStore::load_default();
        let agent_settings = agent_settings_store.settings().clone();
        let recent_workspaces = RecentWorkspaces::load_default();

        let mut app = Self {
            locald: LocaldBridge::new(),
            agent_settings_store,
            agent_settings,
            recent_workspaces,
            selected_id: Some(dashboard.selected_task_id.clone()),
            dashboard,
            dashboard_in_flight: false,
            dashboard_loaded: false,
            input_text: String::new(),
            error: None,
            active_tab: DetailTab::Tests,
            expanded_test: Some(1),
            breakpoints: BTreeSet::from([8, 14]),
            elapsed_anchor: None,
            agent: AgentPanelState::default(),
            code_intel: CodeIntelligenceState::default(),
        };
        app.apply_dashboard(app.dashboard.clone());
        app.remember_current_workspace();
        app.bootstrap_agent_backend();
        app
    }

    fn dispatch_action(&mut self, action: &str) {
        if self.dashboard_in_flight {
            self.error = Some("Dashboard state is still syncing.".into());
            return;
        }
        if !matches!(self.agent.connection, AgentConnectionState::Ready) {
            self.error = Some("Dashboard backend is not ready yet.".into());
            return;
        }
        self.dashboard_in_flight = true;
        self.locald.dispatch_dashboard_action(action);
    }

    fn apply_dashboard(&mut self, dashboard: DashboardState) {
        self.elapsed_anchor = Some((dashboard.elapsed_seconds, Instant::now()));

        let next_selected = self
            .selected_id
            .clone()
            .filter(|current| dashboard.tasks.iter().any(|task| task.id == *current))
            .unwrap_or_else(|| dashboard.selected_task_id.clone());

        if dashboard.detail.debug_session.active {
            self.active_tab = DetailTab::Debug;
        }

        self.selected_id = Some(next_selected);
        self.dashboard = dashboard;
    }

    fn elapsed_seconds(&self) -> u16 {
        self.elapsed_anchor
            .map(|(base, instant)| base.saturating_add(instant.elapsed().as_secs() as u16))
            .unwrap_or(0)
    }

    fn selected_task<'a>(&self, state: &'a DashboardState) -> Option<&'a DashboardTask> {
        self.selected_id
            .as_ref()
            .and_then(|selected_id| state.tasks.iter().find(|task| task.id == *selected_id))
    }

    fn bootstrap_agent_backend(&mut self) {
        self.agent.connection = if self.locald.is_custom_url() {
            AgentConnectionState::Checking
        } else {
            AgentConnectionState::Starting
        };
        self.request_locald_health();
    }

    fn request_dashboard(&mut self) {
        if self.dashboard_in_flight {
            return;
        }
        self.dashboard_in_flight = true;
        self.locald.request_dashboard();
    }

    fn request_locald_health(&mut self) {
        if self.agent.health_in_flight {
            return;
        }
        self.agent.health_in_flight = true;
        self.agent.last_health_check = Some(Instant::now());
        self.locald.request_health();
    }

    fn request_agent_providers(&mut self) {
        if self.agent.providers_in_flight {
            return;
        }
        self.agent.providers_in_flight = true;
        self.locald.request_providers();
    }

    fn request_agent_sessions(&mut self) {
        if self.agent.sessions_in_flight {
            return;
        }
        self.agent.sessions_in_flight = true;
        self.locald.request_sessions();
    }

    fn request_agent_session(&mut self, session_id: &str) {
        if self.agent.session_in_flight {
            return;
        }
        self.agent.session_in_flight = true;
        self.locald.request_session(session_id);
    }

    fn request_agent_events(&mut self, session_id: &str, since: u64) {
        if self.agent.events_in_flight {
            return;
        }
        self.agent.events_in_flight = true;
        self.agent.last_events_poll = Some(Instant::now());
        self.locald.request_events(session_id, since);
    }

    fn request_lsp_servers(&mut self) {
        if self.code_intel.servers_in_flight {
            return;
        }
        self.code_intel.servers_in_flight = true;
        self.locald.request_lsp_servers();
    }

    fn request_current_file_analysis(&mut self) {
        let Some((root, path)) = self.current_code_analysis_target() else {
            self.code_intel.analysis = None;
            self.code_intel.analysis_target = None;
            self.code_intel.insight = None;
            self.code_intel.insight_target = None;
            return;
        };

        let target = format!("{root}::{path}");
        if self.code_intel.analysis_in_flight
            || self.code_intel.analysis_target.as_deref() == Some(target.as_str())
        {
            return;
        }

        self.code_intel.analysis_in_flight = true;
        self.code_intel.analysis_target = Some(target);
        self.code_intel.analysis = None;
        self.locald
            .request_lsp_analysis(LspDocumentAnalysisRequest { root, path });
    }

    fn refresh_current_file_analysis(&mut self) {
        self.code_intel.analysis_target = None;
        self.request_current_file_analysis();
    }

    fn request_current_file_insight(&mut self) {
        let Some((root, path)) = self.current_code_analysis_target() else {
            self.code_intel.insight = None;
            self.code_intel.insight_target = None;
            return;
        };
        let Some(line) = self.current_code_focus_line() else {
            self.code_intel.insight = None;
            self.code_intel.insight_target = None;
            return;
        };
        let column = 1_u32;
        let target = format!("{root}::{path}:{line}:{column}");
        if self.code_intel.insight_in_flight
            || self.code_intel.insight_target.as_deref() == Some(target.as_str())
        {
            return;
        }

        self.code_intel.insight_in_flight = true;
        self.code_intel.insight_target = Some(target);
        self.code_intel.insight = None;
        self.locald.request_lsp_insight(LspDocumentPositionRequest {
            root,
            path,
            line,
            column,
        });
    }

    fn refresh_current_file_insight(&mut self) {
        self.code_intel.insight_target = None;
        self.request_current_file_insight();
    }

    fn persist_agent_settings(&mut self) {
        if let Err(error) = self.agent_settings_store.save(self.agent_settings.clone()) {
            self.error = Some(error);
        }
    }

    fn provider_enabled(&self, provider: &AgentProvider) -> bool {
        match provider.kind {
            AgentProviderKind::Cli => self.agent_settings.allow_cli_provider,
            AgentProviderKind::Api => self.agent_settings.allow_api_provider,
        }
    }

    fn ensure_selected_provider(&mut self) {
        if self.agent.providers.is_empty() {
            return;
        }

        if let Some(selected_id) = self.agent.selected_provider_id.as_deref() {
            if self.agent.providers.iter().any(|provider| {
                provider.id == selected_id && provider.available && self.provider_enabled(provider)
            }) {
                return;
            }
        }

        let preferred = self
            .agent
            .providers
            .iter()
            .find(|provider| {
                self.agent_settings.selected_provider_id.as_deref() == Some(provider.id.as_str())
                    && provider.available
                    && self.provider_enabled(provider)
            })
            .or_else(|| {
                self.agent.providers.iter().find(|provider| {
                    provider.id == "cli-local"
                        && provider.available
                        && self.provider_enabled(provider)
                })
            })
            .or_else(|| {
                self.agent
                    .providers
                    .iter()
                    .find(|provider| provider.available && self.provider_enabled(provider))
            });

        self.agent.selected_provider_id = preferred.map(|provider| provider.id.clone());
        if self.agent.selected_provider_id != self.agent_settings.selected_provider_id {
            self.agent_settings.selected_provider_id = self.agent.selected_provider_id.clone();
            self.persist_agent_settings();
        }
    }

    fn selected_provider(&self) -> Option<&AgentProvider> {
        let selected_id = self.agent.selected_provider_id.as_deref()?;
        self.agent
            .providers
            .iter()
            .find(|provider| provider.id == selected_id)
    }

    fn current_provider_model(&self, provider: &AgentProvider) -> Option<String> {
        match provider.kind {
            AgentProviderKind::Cli => None,
            AgentProviderKind::Api => {
                let model = self.agent_settings.api_model.trim();
                if model.is_empty() {
                    provider.default_model.clone()
                } else {
                    Some(model.into())
                }
            }
        }
    }

    fn current_provider_config(
        &self,
        provider: &AgentProvider,
    ) -> Option<AgentSessionProviderConfig> {
        match provider.kind {
            AgentProviderKind::Cli => {
                let command = parse_cli_command(&self.agent_settings.cli_command);
                command.map(|command| AgentSessionProviderConfig {
                    command: Some(command),
                    base_url: None,
                    auth_env: None,
                    api_key: None,
                })
            }
            AgentProviderKind::Api => {
                let base_url = self.agent_settings.api_base_url.trim();
                let auth_env = self.agent_settings.api_auth_env.trim();
                let api_key = self.agent_settings.api_key.trim();

                let has_any = !base_url.is_empty() || !auth_env.is_empty() || !api_key.is_empty();
                has_any.then(|| AgentSessionProviderConfig {
                    command: None,
                    base_url: (!base_url.is_empty()).then(|| base_url.into()),
                    auth_env: (!auth_env.is_empty()).then(|| auth_env.into()),
                    api_key: (!api_key.is_empty()).then(|| api_key.into()),
                })
            }
        }
    }

    fn current_execution_policy(&self) -> AgentExecutionPolicy {
        AgentExecutionPolicy {
            approval_policy: if self.agent_settings.require_run_approval {
                AgentApprovalPolicy::Manual
            } else {
                AgentApprovalPolicy::Auto
            },
            allow_local_cli: self.agent_settings.allow_cli_provider,
            allow_remote_api: self.agent_settings.allow_api_provider,
        }
    }

    fn request_selected_provider_test(&mut self) {
        let Some(provider) = self.selected_provider().cloned() else {
            self.error = Some("No AI provider is selected.".into());
            return;
        };
        self.agent.provider_test_in_flight = true;
        self.agent.provider_test_result = None;
        self.locald.test_provider(AgentProviderTestRequest {
            provider_id: provider.id.clone(),
            model: self.current_provider_model(&provider),
            provider_config: self.current_provider_config(&provider),
        });
    }

    fn start_session_with_input(&mut self, input: String) {
        let Some(provider) = self.selected_provider().cloned() else {
            self.error = Some("No AI provider is available from locald.".into());
            return;
        };

        if !provider.available || !self.provider_enabled(&provider) {
            self.error = Some(format!(
                "Provider `{}` is currently disabled.",
                provider.label
            ));
            return;
        }

        self.agent.session_in_flight = true;
        self.agent.bootstrap_session_input = Some(input.clone());
        self.locald.create_session(CreateAgentSessionRequest {
            provider_id: provider.id.clone(),
            prompt: String::new(),
            title: Some(summarize_agent_prompt(&input)),
            cwd: Some(self.agent_cwd()),
            model: self.current_provider_model(&provider),
            provider_config: self.current_provider_config(&provider),
            execution_policy: Some(self.current_execution_policy()),
        });
        self.error = None;
    }

    fn confirm_or_start_session(&mut self, input: String) {
        if self.agent_settings.confirm_before_new_session {
            self.agent.pending_session_input = Some(input);
        } else {
            self.start_session_with_input(input);
        }
    }

    fn confirm_pending_session_start(&mut self) {
        if let Some(input) = self.agent.pending_session_input.take() {
            self.start_session_with_input(input.clone());
            if !self.agent.session_in_flight {
                self.input_text = input;
            }
        }
    }

    fn cancel_pending_session_start(&mut self) {
        if let Some(input) = self.agent.pending_session_input.take() {
            self.input_text = input;
        }
    }

    fn agent_cwd(&self) -> String {
        let root = self.dashboard.detail.workspace.repository.root.trim();
        if root.is_empty() {
            env::current_dir()
                .map(|cwd| cwd.display().to_string())
                .unwrap_or_else(|_| ".".into())
        } else {
            root.to_string()
        }
    }

    fn current_workspace_root(&self) -> Option<PathBuf> {
        let root = self.dashboard.detail.workspace.repository.root.trim();
        if root.is_empty() {
            None
        } else {
            Some(PathBuf::from(root))
        }
    }

    fn remember_current_workspace(&mut self) {
        if let Some(root) = self.current_workspace_root() {
            if let Err(error) = self.recent_workspaces.remember(&root) {
                self.error = Some(error);
            }
        }
    }

    fn clear_code_intelligence(&mut self) {
        self.code_intel.analysis = None;
        self.code_intel.insight = None;
        self.code_intel.analysis_target = None;
        self.code_intel.insight_target = None;
        self.code_intel.focus_line = None;
        self.code_intel.analysis_in_flight = false;
        self.code_intel.insight_in_flight = false;
    }

    fn handle_dashboard_action_side_effect(&mut self, action: &str) {
        match action {
            "start-debug" => {
                self.selected_id = Some("cards".into());
                self.active_tab = DetailTab::Debug;
            }
            "generate-tests" | "apply-fix" => {
                self.selected_id = Some("cards".into());
            }
            "sync-workspace" | "request-review" => {
                self.selected_id = Some("cards".into());
                self.active_tab = DetailTab::Workspace;
            }
            _ => {}
        }
    }

    fn switch_workspace(&mut self, workspace_root: PathBuf) {
        if self.dashboard_in_flight {
            self.error = Some("Dashboard state is still syncing.".into());
            return;
        }
        if !matches!(self.agent.connection, AgentConnectionState::Ready) {
            self.error = Some("Dashboard backend is not ready yet.".into());
            return;
        }
        self.dashboard_in_flight = true;
        self.locald
            .switch_dashboard_workspace(&workspace_root.display().to_string());
    }

    fn open_project_picker(&mut self) {
        let mut dialog = FileDialog::new();
        if let Some(root) = self.current_workspace_root() {
            dialog = dialog.set_directory(root);
        }

        if let Some(workspace_root) = dialog.pick_folder() {
            self.switch_workspace(workspace_root);
        }
    }

    fn switch_to_recent_workspace(&mut self, workspace_root: &str) {
        self.switch_workspace(PathBuf::from(workspace_root));
    }

    fn toggle_workspace_pin(&mut self, workspace_root: &str) {
        if let Err(error) = self.recent_workspaces.toggle_pinned(workspace_root) {
            self.error = Some(error);
        } else {
            self.error = None;
        }
    }

    fn forget_workspace(&mut self, workspace_root: &str) {
        if let Err(error) = self.recent_workspaces.remove(workspace_root) {
            self.error = Some(error);
        } else {
            self.error = None;
        }
    }

    fn prune_missing_workspaces(&mut self) {
        match self.recent_workspaces.prune_missing() {
            Ok(_) => self.error = None,
            Err(error) => self.error = Some(error),
        }
    }

    fn clear_recent_workspaces(&mut self) {
        if let Err(error) = self.recent_workspaces.clear() {
            self.error = Some(error);
        } else {
            self.error = None;
        }
    }

    fn current_code_analysis_target(&self) -> Option<(String, String)> {
        let root = self.dashboard.detail.workspace.repository.root.trim();
        let relative = self.dashboard.detail.code_file.trim();
        if relative.is_empty() {
            return None;
        }

        let root_path = if root.is_empty() {
            env::current_dir().ok()?
        } else {
            PathBuf::from(root)
        };

        let file_path = if Path::new(relative).is_absolute() {
            PathBuf::from(relative)
        } else {
            root_path.join(relative)
        };

        let root_path = root_path.canonicalize().unwrap_or(root_path);
        let file_path = file_path.canonicalize().unwrap_or(file_path);

        Some((
            root_path.display().to_string(),
            file_path.display().to_string(),
        ))
    }

    fn current_code_focus_line(&self) -> Option<u32> {
        self.code_intel
            .focus_line
            .or_else(|| default_focus_line(&self.dashboard.detail))
    }

    fn current_code_insight_target(&self) -> Option<(String, String, u32, u32)> {
        let (root, path) = self.current_code_analysis_target()?;
        let line = self.current_code_focus_line()?;
        Some((root, path, line, 1))
    }

    fn insight_matches_current_position(&self) -> bool {
        let Some(insight) = self.code_intel.insight.as_ref() else {
            return false;
        };
        let Some((root, path, line, column)) = self.current_code_insight_target() else {
            return false;
        };

        insight.root == root
            && insight.path == path
            && insight.line == line
            && insight.column == column
    }

    fn select_code_focus_line(&mut self, line: u32) {
        self.code_intel.focus_line = Some(line);
        self.code_intel.insight_target = None;
    }

    fn analysis_matches_current_file(&self) -> bool {
        let Some(analysis) = self.code_intel.analysis.as_ref() else {
            return false;
        };
        let Some((root, path)) = self.current_code_analysis_target() else {
            return false;
        };

        analysis.root == root && analysis.path == path
    }

    fn reset_agent_session(&mut self) {
        self.agent.session = None;
        self.agent.events.clear();
        self.agent.next_event_cursor = 0;
        self.agent.restored_session = true;
        self.agent.pending_session_input = None;
        self.agent.bootstrap_session_input = None;
        self.error = None;
    }

    fn apply_agent_envelope(&mut self, session: AgentSession, events: Vec<AgentEvent>) {
        self.agent.next_event_cursor = events.iter().map(|event| event.id).max().unwrap_or(0);
        self.agent.session = Some(session);
        self.agent.events = events;
    }

    fn handle_locald_response(&mut self, response: LocaldResponse) {
        match response {
            LocaldResponse::Health(result) => {
                self.agent.health_in_flight = false;
                match result {
                    Ok(()) => {
                        self.agent.connection = AgentConnectionState::Ready;
                        if !self.dashboard_loaded {
                            self.request_dashboard();
                        }
                        if self.agent.providers.is_empty() {
                            self.request_agent_providers();
                        }
                        if !self.agent.restored_session && self.agent.session.is_none() {
                            self.request_agent_sessions();
                        }
                    }
                    Err(error) => {
                        if self.locald.is_custom_url() {
                            self.agent.connection = AgentConnectionState::Error(format!(
                                "Unable to reach {}: {error}",
                                self.locald.base_url()
                            ));
                        } else if !self.agent.startup_attempted {
                            match self.locald.ensure_started() {
                                Ok(_) => {
                                    self.agent.startup_attempted = true;
                                    self.agent.startup_started_at = Some(Instant::now());
                                    self.agent.connection = AgentConnectionState::Starting;
                                }
                                Err(start_error) => {
                                    self.agent.connection =
                                        AgentConnectionState::Error(start_error.clone());
                                    self.error = Some(start_error);
                                }
                            }
                        } else if self
                            .agent
                            .startup_started_at
                            .map(|started_at| started_at.elapsed() > Duration::from_secs(25))
                            .unwrap_or(false)
                        {
                            let message = format!(
                                "Timed out waiting for locald at {}.",
                                self.locald.base_url()
                            );
                            self.agent.connection = AgentConnectionState::Error(message.clone());
                            self.error = Some(message);
                        } else {
                            self.agent.connection = AgentConnectionState::Starting;
                        }
                    }
                }
            }
            LocaldResponse::Dashboard(result) => {
                self.dashboard_in_flight = false;
                match result {
                    Ok(dashboard) => {
                        self.apply_dashboard(dashboard);
                        self.dashboard_loaded = true;
                        self.remember_current_workspace();
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to load dashboard state: {error}"));
                    }
                }
            }
            LocaldResponse::DashboardAction(action, result) => {
                self.dashboard_in_flight = false;
                match result {
                    Ok(dashboard) => {
                        self.apply_dashboard(dashboard);
                        self.dashboard_loaded = true;
                        self.handle_dashboard_action_side_effect(&action);
                        self.remember_current_workspace();
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to update dashboard state: {error}"));
                    }
                }
            }
            LocaldResponse::DashboardWorkspace(_requested_root, result) => {
                self.dashboard_in_flight = false;
                match result {
                    Ok(dashboard) => {
                        self.apply_dashboard(dashboard);
                        self.dashboard_loaded = true;
                        self.remember_current_workspace();
                        self.clear_code_intelligence();
                        self.reset_agent_session();
                        self.agent.restored_session = false;
                        self.active_tab = DetailTab::Workspace;
                        self.error = None;
                        if matches!(self.agent.connection, AgentConnectionState::Ready) {
                            self.request_agent_sessions();
                        }
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to switch workspace: {error}"));
                    }
                }
            }
            LocaldResponse::Providers(result) => {
                self.agent.providers_in_flight = false;
                match result {
                    Ok(envelope) => {
                        self.agent.providers = envelope.providers;
                        self.ensure_selected_provider();
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to load AI providers: {error}"));
                    }
                }
            }
            LocaldResponse::ProviderTest(result) => {
                self.agent.provider_test_in_flight = false;
                match result {
                    Ok(result) => {
                        self.agent.provider_test_result = Some(result);
                        self.error = None;
                    }
                    Err(error) => {
                        self.agent.provider_test_result = None;
                        self.error = Some(format!("Failed to test AI provider: {error}"));
                    }
                }
            }
            LocaldResponse::Sessions(result) => {
                self.agent.sessions_in_flight = false;
                self.agent.restored_session = true;
                match result {
                    Ok(envelope) => {
                        if self.agent.session.is_none() {
                            let current_cwd = self.agent_cwd();
                            let preferred = envelope
                                .sessions
                                .iter()
                                .filter(|session| same_workspace_path(&session.cwd, &current_cwd))
                                .max_by_key(|session| {
                                    session.updated_at.parse::<u64>().unwrap_or(0)
                                })
                                .or_else(|| {
                                    envelope.sessions.iter().max_by_key(|session| {
                                        session.updated_at.parse::<u64>().unwrap_or(0)
                                    })
                                });

                            if let Some(session) = preferred {
                                self.request_agent_session(&session.id);
                            }
                        }
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to list AI sessions: {error}"));
                    }
                }
            }
            LocaldResponse::Session(result) => {
                self.agent.session_in_flight = false;
                match result {
                    Ok(envelope) => {
                        let bootstrap_input = self.agent.bootstrap_session_input.clone();
                        let should_bootstrap_input =
                            bootstrap_input.as_ref().is_some_and(|input| {
                                envelope.session.status == AgentSessionStatus::WaitingInput
                                    && !envelope.events.iter().any(|event| {
                                        event.kind == AgentEventKind::Input
                                            && event.text.as_deref() == Some(input.as_str())
                                    })
                            });
                        self.apply_agent_envelope(envelope.session, envelope.events);
                        if should_bootstrap_input {
                            if let (Some(session_id), Some(input)) = (
                                self.agent
                                    .session
                                    .as_ref()
                                    .map(|session| session.id.clone()),
                                bootstrap_input,
                            ) {
                                self.agent.session_in_flight = true;
                                self.locald.send_input(
                                    &session_id,
                                    AgentSessionInputRequest { text: input },
                                );
                            }
                        } else {
                            self.agent.bootstrap_session_input = None;
                        }
                    }
                    Err(error) => {
                        if let Some(input) = self.agent.bootstrap_session_input.take() {
                            if self.input_text.trim().is_empty() {
                                self.input_text = input;
                            }
                        }
                        self.error = Some(format!("Failed to sync AI session: {error}"));
                    }
                }
            }
            LocaldResponse::Events(result) => {
                self.agent.events_in_flight = false;
                match result {
                    Ok(envelope) => {
                        let previous_cursor = self.agent.next_event_cursor;
                        self.agent.session = Some(envelope.session);
                        for event in envelope.events {
                            if event.id > previous_cursor
                                && !self
                                    .agent
                                    .events
                                    .iter()
                                    .any(|existing| existing.id == event.id)
                            {
                                self.agent.events.push(event);
                            }
                        }
                        self.agent.next_event_cursor = envelope.next_event_id.saturating_sub(1);
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to poll AI events: {error}"));
                    }
                }
            }
            LocaldResponse::LspServers(result) => {
                self.code_intel.servers_in_flight = false;
                match result {
                    Ok(envelope) => {
                        self.code_intel.servers = envelope.servers;
                    }
                    Err(error) => {
                        self.error = Some(format!("Failed to load LSP servers: {error}"));
                    }
                }
            }
            LocaldResponse::LspAnalysis(result) => {
                self.code_intel.analysis_in_flight = false;
                match result {
                    Ok(envelope) => {
                        self.code_intel.analysis_target = Some(format!(
                            "{}::{}",
                            envelope.analysis.root, envelope.analysis.path
                        ));
                        self.code_intel.analysis = Some(envelope.analysis);
                        if self.current_code_focus_line().is_none() {
                            self.code_intel.focus_line = default_focus_line(&self.dashboard.detail);
                        }
                    }
                    Err(error) => {
                        self.code_intel.analysis = None;
                        self.error = Some(format!("Failed to analyze code with LSP: {error}"));
                    }
                }
            }
            LocaldResponse::LspInsight(result) => {
                self.code_intel.insight_in_flight = false;
                match result {
                    Ok(envelope) => {
                        self.code_intel.insight_target = Some(format!(
                            "{}::{}:{}:{}",
                            envelope.insight.root,
                            envelope.insight.path,
                            envelope.insight.line,
                            envelope.insight.column
                        ));
                        self.code_intel.insight = Some(envelope.insight);
                    }
                    Err(error) => {
                        self.code_intel.insight = None;
                        self.error = Some(format!("Failed to inspect code position: {error}"));
                    }
                }
            }
        }
    }

    fn process_locald_responses(&mut self) {
        while let Some(response) = self.locald.try_recv() {
            self.handle_locald_response(response);
        }
    }

    fn tick_agent_backend(&mut self) {
        self.process_locald_responses();

        let health_interval = match self.agent.connection {
            AgentConnectionState::Ready => Duration::from_secs(15),
            _ => Duration::from_secs(2),
        };

        if !self.agent.health_in_flight
            && self
                .agent
                .last_health_check
                .map(|check| check.elapsed() >= health_interval)
                .unwrap_or(true)
        {
            self.request_locald_health();
        }

        if !matches!(self.agent.connection, AgentConnectionState::Ready) {
            return;
        }

        if !self.dashboard_loaded && !self.dashboard_in_flight {
            self.request_dashboard();
        }

        if self.agent.providers.is_empty() && !self.agent.providers_in_flight {
            self.request_agent_providers();
        }

        if self.code_intel.servers.is_empty() && !self.code_intel.servers_in_flight {
            self.request_lsp_servers();
        }

        if !self.agent.restored_session
            && self.agent.session.is_none()
            && !self.agent.sessions_in_flight
        {
            self.request_agent_sessions();
        }

        let should_sync_analysis = self.active_tab == DetailTab::Code
            && (!self.analysis_matches_current_file() || self.code_intel.analysis.is_none());
        if should_sync_analysis && !self.code_intel.analysis_in_flight {
            self.request_current_file_analysis();
        }

        let should_sync_insight = self.active_tab == DetailTab::Code
            && self.current_code_insight_target().is_some()
            && (!self.insight_matches_current_position() || self.code_intel.insight.is_none());
        if should_sync_insight && !self.code_intel.insight_in_flight {
            self.request_current_file_insight();
        }

        let should_poll_events = self
            .agent
            .session
            .as_ref()
            .map(|session| matches!(session.status, AgentSessionStatus::Running))
            .unwrap_or(false);

        if should_poll_events
            && !self.agent.events_in_flight
            && self
                .agent
                .last_events_poll
                .map(|poll| poll.elapsed() >= Duration::from_millis(700))
                .unwrap_or(true)
        {
            if let Some(session_id) = self
                .agent
                .session
                .as_ref()
                .map(|session| session.id.clone())
            {
                self.request_agent_events(&session_id, self.agent.next_event_cursor);
            }
        }
    }

    fn submit_prompt(&mut self) {
        let input = self.input_text.trim().to_string();
        if input.is_empty() {
            return;
        }

        if !matches!(self.agent.connection, AgentConnectionState::Ready) {
            self.error = Some("AI backend is not ready yet.".into());
            return;
        }

        if self.agent.session_in_flight || self.agent.events_in_flight {
            self.error =
                Some("AI session is still syncing. Wait for the current request to finish.".into());
            return;
        }

        if self
            .agent
            .session
            .as_ref()
            .map(|session| matches!(session.status, AgentSessionStatus::Running))
            .unwrap_or(false)
        {
            self.error = Some("The current AI session is still running.".into());
            return;
        }

        if let Some(session_id) = self
            .agent
            .session
            .as_ref()
            .map(|session| session.id.clone())
        {
            self.agent.session_in_flight = true;
            self.locald
                .send_input(&session_id, AgentSessionInputRequest { text: input });
            self.input_text.clear();
        } else {
            self.confirm_or_start_session(input.clone());
            if self.agent.pending_session_input.is_some() || self.agent.session_in_flight {
                self.input_text.clear();
            }
        }

        self.error = None;
    }

    fn show_top_bar(&mut self, ctx: &Context, state: &DashboardState) {
        let is_maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));

        TopBottomPanel::top("desktop_title_bar")
            .exact_height(60.0)
            .frame(
                Frame::none()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    window_controls(ui, ctx, is_maximized);
                    ui.add_space(14.0);

                    let logo_rect = badge_rect(ui, vec2(24.0, 24.0));
                    ui.painter()
                        .rect_filled(logo_rect, Rounding::same(6.0), tint(CYAN, 0.55));
                    ui.painter().text(
                        logo_rect.center(),
                        Align2::CENTER_CENTER,
                        "N",
                        FontId::proportional(15.0),
                        BG,
                    );

                    ui.label(
                        RichText::new(&state.product_name)
                            .size(18.0)
                            .strong()
                            .color(TEXT),
                    );
                    chip(ui, &state.badge_label, CYAN);
                    if ui.add(chip_button("Open Project…", BLUE)).clicked() {
                        self.open_project_picker();
                    }
                    ui.menu_button(
                        RichText::new(format!("⑂ {}", state.detail.workspace.repository.name))
                            .monospace()
                            .color(SOFT),
                        |ui| {
                            ui.set_min_width(420.0);
                            ui.label(
                                RichText::new(&state.detail.workspace.repository.root)
                                    .monospace()
                                    .color(DIM),
                            );
                            ui.add_space(6.0);
                            if ui.add(chip_button("Open Project…", BLUE)).clicked() {
                                self.open_project_picker();
                                ui.close_menu();
                            }
                            if ui.add(chip_button("↺ Refresh Workspace", CYAN)).clicked() {
                                self.dispatch_action("sync-workspace");
                                ui.close_menu();
                            }
                            if !self.recent_workspaces.entries().is_empty() {
                                ui.separator();
                                ui.label(
                                    RichText::new("Recent Workspaces").monospace().color(MUTED),
                                );
                                let current_root = self
                                    .current_workspace_root()
                                    .map(|path| path.display().to_string());
                                for entry in self.recent_workspaces.entries().to_vec() {
                                    let is_current =
                                        current_root.as_deref().is_some_and(|current| {
                                            same_workspace_path(current, &entry.path)
                                        });
                                    let missing = !entry.exists();
                                    let label = if is_current {
                                        format!("✓ {} · {}", entry.name, entry.path)
                                    } else if missing {
                                        format!("{} · {} [missing]", entry.name, entry.path)
                                    } else {
                                        format!("{} · {}", entry.name, entry.path)
                                    };
                                    if ui
                                        .add_enabled(
                                            !is_current && !missing,
                                            Button::new(RichText::new(label).monospace().color(
                                                if is_current {
                                                    CYAN
                                                } else if missing {
                                                    DIM
                                                } else {
                                                    SOFT
                                                },
                                            ))
                                            .fill(Color32::TRANSPARENT)
                                            .stroke(Stroke::new(1.0, BORDER)),
                                        )
                                        .clicked()
                                    {
                                        self.switch_to_recent_workspace(&entry.path);
                                        ui.close_menu();
                                    }
                                }
                                ui.add_space(4.0);
                                if ui.add(chip_button("Clear Recent", MUTED)).clicked() {
                                    self.clear_recent_workspaces();
                                    ui.close_menu();
                                }
                            }
                        },
                    );

                    ui.add_space(16.0);
                    let summary_rect = panel_card(ui, CARD, Some(BORDER), |ui| {
                        ui.set_min_width(360.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{} done", state.summary.done)).color(CYAN),
                            );
                            ui.label(
                                RichText::new(format!("{} active", state.summary.running))
                                    .color(VIOLET),
                            );
                            ui.label(RichText::new("·").color(DIM));
                            ui.label(
                                RichText::new(format!(
                                    "{}/{} checks",
                                    state.summary.passed, state.summary.total
                                ))
                                .color(LIME),
                            );
                            ui.label(
                                RichText::new(if state.summary.failed > 0 {
                                    format!("{} fail", state.summary.failed)
                                } else {
                                    "green".into()
                                })
                                .color(if state.summary.failed > 0 { ROSE } else { LIME }),
                            );
                            ui.label(
                                RichText::new(if state.detail.coverage.files.is_empty() {
                                    "cov n/a".into()
                                } else {
                                    format!("cov {}%", state.summary.coverage)
                                })
                                .color(ORANGE),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new("drag").monospace().color(DIM));
                            });
                        });
                    });
                    let drag_response = ui.interact(
                        summary_rect,
                        Id::new("desktop_window_drag"),
                        Sense::click_and_drag(),
                    );
                    if drag_response.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    if drag_response.double_clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                    }

                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_elapsed(self.elapsed_seconds()))
                                .monospace()
                                .color(DIM),
                        );
                        ui.label(RichText::new(&state.spend_label).monospace().color(MUTED));
                        chip(ui, &state.model_label, VIOLET);
                        chip(ui, &state.environment_label, BLUE);
                    });
                });
            });
    }

    fn show_error_banner(&mut self, ctx: &Context) {
        if let Some(error) = self.error.clone() {
            TopBottomPanel::top("desktop_error_banner")
                .exact_height(36.0)
                .frame(
                    Frame::none()
                        .fill(tint(ROSE, 0.10))
                        .stroke(Stroke::new(1.0, tint(ROSE, 0.24)))
                        .inner_margin(Margin::symmetric(14.0, 8.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Runtime").monospace().color(ROSE).strong());
                        ui.label(RichText::new(error).monospace().color(ROSE));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(chip_button("Dismiss", CYAN)).clicked() {
                                self.error = None;
                            }
                        });
                    });
                });
        }
    }

    fn show_agent_panel(&mut self, ctx: &Context) {
        SidePanel::left("desktop_agent_panel")
            .default_width(360.0)
            .min_width(300.0)
            .frame(Frame::none().fill(SURFACE))
            .show(ctx, |ui| {
                Frame::none()
                    .fill(SURFACE)
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        panel_card(ui, ELEVATED, Some(BORDER), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("AI Console").size(18.0).strong().color(TEXT));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.add(chip_button("↺ Reconnect", CYAN)).clicked() {
                                        self.request_locald_health();
                                    }
                                    chip(
                                        ui,
                                        agent_connection_label(&self.agent.connection),
                                        agent_connection_color(&self.agent.connection),
                                    );
                                });
                            });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    self.locald.base_url(),
                                    if self.locald.started_by_app() {
                                        "managed locald"
                                    } else {
                                        "external locald"
                                    }
                                ))
                                .monospace()
                                .color(DIM),
                            );
                            if let AgentConnectionState::Error(message) = &self.agent.connection {
                                ui.add_space(6.0);
                                ui.label(RichText::new(message).monospace().color(ROSE));
                            }
                        });

                        ui.add_space(8.0);
                        panel_card(ui, CARD, Some(BORDER), |ui| {
                            let mut settings_changed = false;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Providers").monospace().color(DIM).strong());
                                let can_switch = self.agent.session.is_none();
                                if self.agent.providers.is_empty() {
                                    ui.label(
                                        RichText::new("Waiting for locald to publish providers...")
                                            .monospace()
                                            .color(MUTED),
                                    );
                                } else {
                                    for provider in &self.agent.providers {
                                        let selected = self
                                            .agent
                                            .selected_provider_id
                                            .as_deref()
                                            == Some(provider.id.as_str());
                                        let tone = if provider.id == "api-remote" {
                                            GOLD
                                        } else {
                                            CYAN
                                        };
                                        let button = Button::new(
                                            RichText::new(format!(
                                                "{}{}",
                                                provider.label,
                                                if provider.available { "" } else { " unavailable" }
                                            ))
                                            .monospace()
                                            .color(if selected { tone } else { DIM }),
                                        )
                                            .fill(if selected {
                                                tint(tone, 0.12)
                                            } else {
                                                Color32::TRANSPARENT
                                            })
                                        .stroke(Stroke::new(
                                            1.0,
                                            if selected { tone } else { BORDER },
                                        ))
                                        .rounding(Rounding::same(8.0));

                                        if ui
                                            .add_enabled(
                                                can_switch
                                                    && provider.available
                                                    && self.provider_enabled(provider),
                                                button,
                                            )
                                            .clicked()
                                        {
                                            self.agent.selected_provider_id = Some(provider.id.clone());
                                            self.agent_settings.selected_provider_id =
                                                Some(provider.id.clone());
                                            settings_changed = true;
                                        }
                                    }
                                }
                            });
                            if self.agent.session.is_some() {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("Provider changes apply to the next session.")
                                        .monospace()
                                        .color(DIM),
                                );
                            }

                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                settings_changed |= ui
                                    .checkbox(
                                        &mut self.agent_settings.allow_cli_provider,
                                        "Allow local CLI",
                                    )
                                    .changed();
                                settings_changed |= ui
                                    .checkbox(
                                        &mut self.agent_settings.allow_api_provider,
                                        "Allow remote API",
                                    )
                                    .changed();
                                settings_changed |= ui
                                    .checkbox(
                                        &mut self.agent_settings.confirm_before_new_session,
                                        "Confirm before new session",
                                    )
                                    .changed();
                                settings_changed |= ui
                                    .checkbox(
                                        &mut self.agent_settings.require_run_approval,
                                        "Require approval before run",
                                    )
                                    .changed();
                            });

                            if let Some(provider) = self.selected_provider().cloned() {
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(format!("Active Provider · {}", provider.label))
                                        .monospace()
                                        .color(MUTED),
                                );
                                ui.add_space(6.0);
                                match provider.kind {
                                    AgentProviderKind::Cli => {
                                        ui.label(
                                            RichText::new("Command")
                                                .monospace()
                                                .color(DIM),
                                        );
                                        settings_changed |= ui
                                            .add(
                                                TextEdit::singleline(
                                                    &mut self.agent_settings.cli_command,
                                                )
                                                .hint_text(
                                                    provider
                                                        .command
                                                        .as_ref()
                                                        .map(|command| command.join(" "))
                                                        .unwrap_or_else(|| "codex".into()),
                                                )
                                                .font(FontId::monospace(13.0))
                                                .desired_width(f32::INFINITY),
                                            )
                                            .changed();
                                    }
                                    AgentProviderKind::Api => {
                                        ui.label(RichText::new("Model").monospace().color(DIM));
                                        settings_changed |= ui
                                            .add(
                                                TextEdit::singleline(
                                                    &mut self.agent_settings.api_model,
                                                )
                                                .hint_text(
                                                    provider
                                                        .default_model
                                                        .clone()
                                                        .unwrap_or_else(|| "gpt-5.1".into()),
                                                )
                                                .font(FontId::monospace(13.0))
                                                .desired_width(f32::INFINITY),
                                            )
                                            .changed();
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Base URL")
                                                .monospace()
                                                .color(DIM),
                                        );
                                        settings_changed |= ui
                                            .add(
                                                TextEdit::singleline(
                                                    &mut self.agent_settings.api_base_url,
                                                )
                                                .font(FontId::monospace(13.0))
                                                .desired_width(f32::INFINITY),
                                            )
                                            .changed();
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Auth Env")
                                                .monospace()
                                                .color(DIM),
                                        );
                                        settings_changed |= ui
                                            .add(
                                                TextEdit::singleline(
                                                    &mut self.agent_settings.api_auth_env,
                                                )
                                                .font(FontId::monospace(13.0))
                                                .desired_width(f32::INFINITY),
                                            )
                                            .changed();
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("API Key · System Keychain")
                                                .monospace()
                                                .color(DIM),
                                        );
                                        settings_changed |= ui
                                            .add(
                                                TextEdit::singleline(
                                                    &mut self.agent_settings.api_key,
                                                )
                                                .password(true)
                                                .hint_text("Saved in Keychain; leave empty to use Auth Env")
                                                .font(FontId::monospace(13.0))
                                                .desired_width(f32::INFINITY),
                                            )
                                            .changed();
                                    }
                                }

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add_enabled(
                                            !self.agent.provider_test_in_flight,
                                            chip_button("Test Provider", BLUE),
                                        )
                                        .clicked()
                                    {
                                        self.request_selected_provider_test();
                                    }
                                    if self.agent.provider_test_in_flight {
                                        chip(ui, "testing", GOLD);
                                    } else if let Some(result) =
                                        self.agent.provider_test_result.as_ref()
                                    {
                                        chip(
                                            ui,
                                            if result.ok { "ready" } else { "failed" },
                                            if result.ok { LIME } else { ROSE },
                                        );
                                    }
                                });

                                if let Some(result) = self.agent.provider_test_result.as_ref() {
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(&result.summary)
                                            .monospace()
                                            .color(if result.ok { LIME } else { ROSE }),
                                    );
                                    if let Some(detail) = &result.detail {
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(detail).monospace().color(DIM));
                                    }
                                }
                            }

                            if settings_changed {
                                self.persist_agent_settings();
                                self.ensure_selected_provider();
                            }
                        });

                        ui.add_space(8.0);
                        panel_card(ui, CARD, Some(BORDER), |ui| {
                            if let Some(session) = self.agent.session.clone() {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&session.title).strong().color(TEXT));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if matches!(session.status, AgentSessionStatus::Running)
                                            && ui.add(chip_button("■ Cancel", ROSE)).clicked()
                                        {
                                            self.agent.session_in_flight = true;
                                            self.locald.cancel_session(&session.id);
                                        }
                                        if ui.add(chip_button("＋ New Session", CYAN)).clicked() {
                                            self.reset_agent_session();
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    chip(ui, &session.provider_id, VIOLET);
                                    chip(
                                        ui,
                                        agent_session_status_label(session.status),
                                        workspace_status_color(agent_session_status_label(
                                            session.status,
                                        )),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!("cwd · {}", session.cwd))
                                        .monospace()
                                        .color(DIM),
                                );
                                if let Some(pending) = session.pending_approval.clone() {
                                    ui.add_space(10.0);
                                    panel_card(ui, tint(GOLD, 0.08), Some(tint(GOLD, 0.20)), |ui| {
                                        ui.label(
                                            RichText::new("Approval Required")
                                                .monospace()
                                                .color(GOLD)
                                                .strong(),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(&pending.summary).monospace().color(SOFT));
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(&pending.reason).monospace().color(DIM));
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(&pending.input).monospace().color(SOFT));
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            if ui.add(chip_button("Approve Run", CYAN)).clicked() {
                                                self.agent.session_in_flight = true;
                                                self.locald.resolve_session_approval(&session.id, true);
                                            }
                                            if ui.add(chip_button("Reject", MUTED)).clicked() {
                                                self.agent.session_in_flight = true;
                                                self.locald
                                                    .resolve_session_approval(&session.id, false);
                                            }
                                        });
                                    });
                                }
                            } else {
                                ui.label(RichText::new("No active AI session").strong().color(TEXT));
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "The first prompt will create a session through /api/agent/sessions and continue over the same session id.",
                                    )
                                    .monospace()
                                    .color(DIM),
                                );
                                if let Some(pending) = self.agent.pending_session_input.clone() {
                                    ui.add_space(10.0);
                                    panel_card(ui, tint(BLUE, 0.08), Some(tint(BLUE, 0.20)), |ui| {
                                        ui.label(
                                            RichText::new("Pending Session Start")
                                                .monospace()
                                                .color(BLUE)
                                                .strong(),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(pending).monospace().color(SOFT));
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            if ui.add(chip_button("Start Session", CYAN)).clicked() {
                                                self.confirm_pending_session_start();
                                            }
                                            if ui.add(chip_button("Cancel", MUTED)).clicked() {
                                                self.cancel_pending_session_start();
                                            }
                                        });
                                    });
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ScrollArea::vertical()
                            .id_source("desktop_agent_events")
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                if self.agent.events.is_empty() {
                                    panel_card(ui, CARD, Some(BORDER), |ui| {
                                        ui.label(
                                            RichText::new("No AI events yet.")
                                                .monospace()
                                                .color(DIM),
                                        );
                                    });
                                } else {
                                    for event in &self.agent.events {
                                        self.agent_event_row(ui, event);
                                        ui.add_space(6.0);
                                    }
                                }
                            });
                    });
            });
    }

    fn agent_event_row(&self, ui: &mut Ui, event: &AgentEvent) {
        let (tone, label) = match event.kind {
            AgentEventKind::Input => (CYAN, "user"),
            AgentEventKind::Message => (VIOLET, event.role.as_deref().unwrap_or("assistant")),
            AgentEventKind::Status => (GOLD, "status"),
            AgentEventKind::ApprovalRequired => (GOLD, "approval"),
            AgentEventKind::Error => (ROSE, "error"),
            AgentEventKind::System => (BLUE, "system"),
        };

        panel_card(ui, tint(tone, 0.08), Some(tint(tone, 0.18)), |ui| {
            ui.horizontal(|ui| {
                chip(ui, label, tone);
                if let Some(role) = &event.role {
                    ui.label(RichText::new(role).monospace().color(DIM));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&event.created_at).monospace().color(DIM));
                });
            });
            if let Some(text) = &event.text {
                ui.add_space(6.0);
                ui.label(RichText::new(text).monospace().color(SOFT));
            }
            if let Some(detail) = &event.detail {
                ui.add_space(4.0);
                ui.label(RichText::new(detail).monospace().color(MUTED));
            }
        });
    }

    fn show_prompt_bar(&mut self, ctx: &Context) {
        let provider_ready = self
            .selected_provider()
            .map(|provider| provider.available && self.provider_enabled(provider))
            .unwrap_or(false);
        let send_enabled = matches!(self.agent.connection, AgentConnectionState::Ready)
            && !self.input_text.trim().is_empty()
            && !self.agent.session_in_flight
            && !self.agent.events_in_flight
            && (self.agent.session.is_some() || provider_ready)
            && !self
                .agent
                .session
                .as_ref()
                .map(|session| {
                    matches!(
                        session.status,
                        AgentSessionStatus::Running | AgentSessionStatus::AwaitingApproval
                    )
                })
                .unwrap_or(false);
        let send_label = if self.agent.session.is_none() {
            "Start Session"
        } else {
            "Send"
        };
        let hint_text = match self.agent.connection {
            AgentConnectionState::Ready => {
                "Ask the repo agent to inspect code, run local CLI workflows, or summarize state"
            }
            AgentConnectionState::Starting => "Starting locald and waiting for providers...",
            AgentConnectionState::Checking => "Checking locald health...",
            AgentConnectionState::Error(_) => {
                "AI backend unavailable. Reconnect after locald is ready."
            }
        };

        TopBottomPanel::bottom("desktop_prompt_bar")
            .exact_height(76.0)
            .frame(
                Frame::none()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .inner_margin(Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    Frame::none()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, BORDER_LIT))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(320.0));
                            let response = ui.add_sized(
                                [ui.available_width() - 8.0, 24.0],
                                TextEdit::singleline(&mut self.input_text)
                                    .hint_text(hint_text)
                                    .font(FontId::monospace(13.0))
                                    .text_color(TEXT)
                                    .desired_width(f32::INFINITY),
                            );

                            if response.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            {
                                self.submit_prompt();
                            }
                        });

                    if ui
                        .add_enabled_ui(send_enabled, |ui| {
                            ui.add_sized([140.0, 42.0], chip_button(send_label, CYAN))
                        })
                        .inner
                        .clicked()
                    {
                        self.submit_prompt();
                    }
                });
            });
    }

    fn show_graph(&mut self, ui: &mut Ui, state: &DashboardState) {
        ScrollArea::both()
            .id_source("desktop_graph_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (canvas_rect, _) = ui.allocate_exact_size(CANVAS_SIZE, Sense::hover());
                let painter = ui.painter_at(canvas_rect);

                draw_canvas_background(&painter, canvas_rect);

                let task_rects = state
                    .tasks
                    .iter()
                    .map(|task| {
                        let rect = Rect::from_min_size(
                            canvas_rect.min + vec2(task.x as f32, task.y as f32),
                            vec2(task.w.unwrap_or(200) as f32, task.nh.unwrap_or(130) as f32),
                        );
                        (task.id.clone(), rect)
                    })
                    .collect::<HashMap<_, _>>();

                for connection in &state.connections {
                    draw_connection(&painter, &task_rects, connection);
                }

                for task in &state.tasks {
                    if let Some(rect) = task_rects.get(&task.id) {
                        let response = ui.interact(
                            *rect,
                            Id::new(("desktop_task", task.id.clone())),
                            Sense::click(),
                        );
                        if response.clicked() {
                            self.selected_id = Some(task.id.clone());
                        }
                        draw_task_card(
                            &painter,
                            *rect,
                            task,
                            self.selected_id.as_deref() == Some(task.id.as_str()),
                        );
                    }
                }
            });
    }

    fn show_task_spotlight(&mut self, ui: &mut Ui, task: &DashboardTask) {
        Frame::none()
            .fill(SURFACE)
            .inner_margin(Margin::same(14.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&task.title).size(18.0).strong().color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(chip_button("Close", MUTED)).clicked() {
                                self.selected_id = None;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    chip(ui, &task.status, status_color(&task.status));
                    ui.add_space(10.0);
                    ui.label(RichText::new(&task.desc).color(SOFT));

                    if let Some(git) = &task.git {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(format!("Branch · {}", git.branch))
                                .monospace()
                                .color(MUTED),
                        );
                    }

                    if let Some(progress) = task.progress {
                        ui.add_space(14.0);
                        ui.add(
                            egui::ProgressBar::new(progress as f32 / 100.0)
                                .fill(status_color(&task.status))
                                .desired_width(ui.available_width())
                                .text(format!("{progress}%")),
                        );
                    }

                    if let Some(snapshot) = &task.ts {
                        ui.add_space(16.0);
                        test_snapshot(ui, snapshot);
                    }

                    if let Some(live) = &task.live {
                        ui.add_space(16.0);
                        for metric in live {
                            metric_row(ui, metric);
                        }
                    }
                });
            });
    }

    fn show_detail_panel(&mut self, ui: &mut Ui, detail: &DetailPanelState, summary: (u16, u16)) {
        let (passing_tests, failed_tests) = summary;
        let open_reviews = detail
            .reviews
            .iter()
            .filter(|review| review.resolved != Some(true))
            .count();

        Frame::none()
            .fill(SURFACE)
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                self.detail_header(ui, detail);
                ui.add_space(10.0);
                self.detail_actions(ui);
                ui.add_space(8.0);
                self.detail_tabs(ui, detail, passing_tests, open_reviews);
                ui.add_space(10.0);

                ScrollArea::vertical()
                    .id_source("detail_body")
                    .show(ui, |ui| match self.active_tab {
                        DetailTab::Code => self.show_code_tab(ui, detail),
                        DetailTab::Tests => {
                            self.show_tests_tab(ui, detail, passing_tests, failed_tests)
                        }
                        DetailTab::Debug => self.show_debug_tab(ui, detail),
                        DetailTab::Coverage => self.show_coverage_tab(ui, &detail.coverage),
                        DetailTab::Review => self.show_review_tab(ui, detail, open_reviews),
                        DetailTab::Workspace => self.show_workspace_tab(ui, detail),
                        DetailTab::CiCd => self.show_cicd_tab(ui, detail),
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Checks: {passing_tests}/{}", detail.tests.len()))
                            .monospace()
                            .color(DIM),
                    );
                    ui.label(
                        RichText::new(if detail.coverage.files.is_empty() {
                            "Cov: n/a".into()
                        } else {
                            format!("Cov: {}%", detail.coverage.lines)
                        })
                        .monospace()
                        .color(ORANGE),
                    );
                    ui.label(
                        RichText::new(&detail.workspace.source_label)
                            .monospace()
                            .color(VIOLET),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                detail.workspace.repository.name,
                                detail.workspace.repository.remote
                            ))
                            .monospace()
                            .color(DIM),
                        );
                    });
                });
            });
    }

    fn detail_header(&mut self, ui: &mut Ui, detail: &DetailPanelState) {
        panel_card(ui, ELEVATED, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ring(ui, detail.code_coverage, VIOLET, 28.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&detail.title).size(18.0).strong().color(TEXT));
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("⑂ {}", detail.branch))
                                .monospace()
                                .color(ORANGE),
                        );
                        ui.label(
                            RichText::new(format!("+{}", detail.added_lines))
                                .monospace()
                                .color(LIME),
                        );
                        ui.label(
                            RichText::new(format!("-{}", detail.removed_lines))
                                .monospace()
                                .color(ROSE),
                        );
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("Close", MUTED)).clicked() {
                        self.selected_id = None;
                    }
                });
            });
        });
    }

    fn detail_actions(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            self.action_button(ui, "▶ Run Checks", "run-all-tests", LIME);
            self.action_button(ui, "↺ Show Changed Paths", "generate-tests", CYAN);
            self.action_button(ui, "⊙ Debug Status", "start-debug", ROSE);
            self.action_button(ui, "↺ Refresh Workspace", "sync-workspace", BLUE);
            self.action_button(ui, "◎ Refresh GitHub", "request-review", GOLD);
            self.action_button(ui, "▦ Coverage Map", "coverage-tab", ORANGE);
            self.action_button(ui, "↺ Reset", "reset", MUTED);
        });
    }

    fn action_button(&mut self, ui: &mut Ui, label: &str, action: &str, color: Color32) {
        if ui.add(chip_button(label, color)).clicked() {
            if action == "coverage-tab" {
                self.active_tab = DetailTab::Coverage;
            } else {
                self.dispatch_action(action);
            }
        }
    }

    fn detail_tabs(
        &mut self,
        ui: &mut Ui,
        detail: &DetailPanelState,
        passing_tests: u16,
        open_reviews: usize,
    ) {
        ui.horizontal_wrapped(|ui| {
            tab_button(ui, &mut self.active_tab, DetailTab::Code, "{ } Code", CYAN);
            tab_button(
                ui,
                &mut self.active_tab,
                DetailTab::Tests,
                &format!("◆ Checks {passing_tests}/{}", detail.tests.len()),
                LIME,
            );
            tab_button(ui, &mut self.active_tab, DetailTab::Debug, "⊙ Debug", ROSE);
            tab_button(
                ui,
                &mut self.active_tab,
                DetailTab::Coverage,
                "▦ Coverage",
                ORANGE,
            );
            tab_button(
                ui,
                &mut self.active_tab,
                DetailTab::Review,
                &format!("◎ Review {open_reviews}"),
                GOLD,
            );
            tab_button(
                ui,
                &mut self.active_tab,
                DetailTab::Workspace,
                "⑂ Workspace",
                BLUE,
            );
            tab_button(
                ui,
                &mut self.active_tab,
                DetailTab::CiCd,
                "▶ Pipeline",
                BLUE,
            );
        });
    }

    fn show_code_tab(&mut self, ui: &mut Ui, detail: &DetailPanelState) {
        if let Some(max_line) = max_focus_line(detail) {
            if self
                .code_intel
                .focus_line
                .is_some_and(|line| line == 0 || line > max_line)
            {
                self.code_intel.focus_line = None;
            }
        }
        if self.code_intel.focus_line.is_none() {
            self.code_intel.focus_line = default_focus_line(detail);
        }

        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("⚛ {}", detail.code_file))
                        .monospace()
                        .color(CYAN),
                );
                chip(
                    ui,
                    &format!("+{} / -{}", detail.added_lines, detail.removed_lines),
                    LIME,
                );
                chip(
                    ui,
                    &if detail.coverage.files.is_empty() {
                        "coverage n/a".to_string()
                    } else {
                        format!("{}% covered", detail.code_coverage)
                    },
                    ORANGE,
                );
                if let Some(server) = self
                    .code_intel
                    .servers
                    .iter()
                    .find(|server| server.language == "rust")
                {
                    chip(ui, &format!("lsp {}", lsp_server_label(server)), BLUE);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            Button::new(RichText::new("Refresh LSP").monospace().color(TEXT))
                                .fill(ELEVATED)
                                .stroke(Stroke::new(1.0, BORDER_LIT)),
                        )
                        .clicked()
                    {
                        self.refresh_current_file_analysis();
                        self.refresh_current_file_insight();
                    }
                });
            });
        });

        ui.add_space(8.0);
        self.show_code_insights(ui);
        ui.add_space(8.0);
        if detail.code_lines.is_empty() {
            panel_card(ui, CARD, Some(BORDER), |ui| {
                ui.label(
                    RichText::new("No modified file is available for preview.")
                        .monospace()
                        .color(DIM),
                );
            });
            return;
        }
        for line in &detail.code_lines {
            self.code_line_row(
                ui,
                line,
                self.breakpoints.contains(&line.num),
                detail.debug_session.active && line.num == detail.debug_session.paused_line,
                self.current_code_focus_line() == Some(line.num as u32),
            );
        }
    }

    fn code_line_row(
        &mut self,
        ui: &mut Ui,
        line: &CodeLine,
        breakpoint: bool,
        active_line: bool,
        focused_line: bool,
    ) {
        let is_divider = line.num == 0;
        let fill = if active_line && focused_line {
            tint(BLUE, 0.18)
        } else if active_line {
            tint(GOLD, 0.12)
        } else if focused_line {
            tint(BLUE, 0.10)
        } else if line.added == Some(true) {
            tint(LIME, 0.08)
        } else if line.removed == Some(true) {
            tint(ROSE, 0.08)
        } else if line.highlight == Some(true) {
            tint(VIOLET, 0.06)
        } else {
            Color32::TRANSPARENT
        };

        let line_response = Frame::none()
            .fill(fill)
            .stroke(Stroke::new(
                if breakpoint { 2.0 } else { 1.0 },
                if breakpoint { ROSE } else { BORDER },
            ))
            .inner_margin(Margin::symmetric(6.0, 4.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let coverage = match line.covered {
                        Some(true) => LIME,
                        Some(false) => ROSE,
                        None => Color32::TRANSPARENT,
                    };
                    let coverage_rect = badge_rect(ui, vec2(4.0, 18.0));
                    ui.painter()
                        .rect_filled(coverage_rect, Rounding::same(1.0), coverage);

                    if is_divider {
                        ui.add_space(24.0);
                    } else {
                        let marker = if breakpoint { "●" } else { "○" };
                        if ui
                            .add(
                                Button::new(
                                    RichText::new(marker).monospace().color(if breakpoint {
                                        ROSE
                                    } else {
                                        DIM
                                    }),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            if !self.breakpoints.insert(line.num) {
                                self.breakpoints.remove(&line.num);
                            }
                        }
                    }

                    ui.label(
                        RichText::new(if is_divider {
                            "…".into()
                        } else {
                            format!("{:>3}", line.num)
                        })
                        .monospace()
                        .color(DIM),
                    );
                    ui.label(
                        RichText::new(if line.added == Some(true) {
                            "+"
                        } else if line.removed == Some(true) {
                            "−"
                        } else {
                            " "
                        })
                        .monospace()
                        .color(if line.added == Some(true) { LIME } else { ROSE }),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new(&line.code).monospace().color(SOFT));
                    if active_line {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("◀ paused").monospace().color(GOLD));
                        });
                    } else if focused_line {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("◀ focus").monospace().color(BLUE));
                        });
                    }
                });
            });

        if !is_divider {
            let response = ui.interact(
                line_response.response.rect,
                Id::new(("code-line", &self.dashboard.detail.code_file, line.num)),
                Sense::click(),
            );
            if response.clicked() {
                self.select_code_focus_line(line.num as u32);
            }
        }
    }

    fn current_code_analysis(&self) -> Option<&LspDocumentAnalysis> {
        if !self.analysis_matches_current_file() {
            return None;
        }

        self.code_intel.analysis.as_ref()
    }

    fn current_code_insight(&self) -> Option<&LspDocumentPositionInsight> {
        if !self.insight_matches_current_position() {
            return None;
        }

        self.code_intel.insight.as_ref()
    }

    fn show_code_insights(&mut self, ui: &mut Ui) {
        if self.code_intel.analysis_in_flight {
            panel_card(ui, ELEVATED, Some(BORDER), |ui| {
                ui.label(
                    RichText::new("Loading rust-analyzer diagnostics and symbols…")
                        .monospace()
                        .color(SOFT),
                );
            });
            return;
        }

        let Some(analysis) = self.current_code_analysis().cloned() else {
            panel_card(ui, ELEVATED, Some(BORDER), |ui| {
                ui.label(
                    RichText::new("No live code intelligence is loaded for this file yet.")
                        .monospace()
                        .color(DIM),
                );
            });
            return;
        };

        let (error_count, warning_count, info_count, hint_count) =
            diagnostic_counts(&analysis.diagnostics);
        let max_line = max_focus_line(&self.dashboard.detail);
        let mut focus_line = self.current_code_focus_line().unwrap_or(1);

        panel_card(ui, ELEVATED, Some(BORDER), |ui| {
            ui.horizontal_wrapped(|ui| {
                chip(
                    ui,
                    lsp_analysis_label(&analysis),
                    lsp_analysis_color(analysis.status),
                );
                chip(
                    ui,
                    &format!("{} diagnostics", analysis.diagnostics.len()),
                    BLUE,
                );
                chip(ui, &format!("{} symbols", analysis.symbols.len()), CYAN);
                if error_count > 0 {
                    chip(ui, &format!("{error_count} errors"), ROSE);
                }
                if warning_count > 0 {
                    chip(ui, &format!("{warning_count} warnings"), ORANGE);
                }
                if info_count > 0 {
                    chip(ui, &format!("{info_count} info"), BLUE);
                }
                if hint_count > 0 {
                    chip(ui, &format!("{hint_count} hints"), MUTED);
                }
                if let Some(max_line) = max_line {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Focus").monospace().color(DIM));
                    let response = ui.add(
                        DragValue::new(&mut focus_line)
                            .clamp_range(1..=max_line)
                            .speed(1.0)
                            .prefix("L"),
                    );
                    if response.changed() {
                        self.select_code_focus_line(focus_line);
                    }
                }
                if self.code_intel.insight_in_flight {
                    chip(ui, "inspecting", GOLD);
                } else if let Some(insight) = self.current_code_insight().cloned() {
                    chip(
                        ui,
                        &format!(
                            "{} defs · {} refs",
                            insight.definitions.len(),
                            insight.references.len()
                        ),
                        if matches!(insight.status, LspAnalysisStatus::Ready) {
                            BLUE
                        } else {
                            ROSE
                        },
                    );
                }
            });

            if let Some(error) = &analysis.error {
                ui.add_space(8.0);
                ui.label(RichText::new(error).monospace().color(ROSE));
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("Position Insights").strong().color(SOFT));
            ui.add_space(6.0);
            if self.code_intel.insight_in_flight {
                ui.label(
                    RichText::new("Resolving hover, definitions, and references…")
                        .monospace()
                        .color(SOFT),
                );
            } else if let Some(insight) = self.current_code_insight().cloned() {
                if let Some(error) = &insight.error {
                    ui.label(RichText::new(error).monospace().color(ROSE));
                    ui.add_space(6.0);
                }

                show_hover_section(ui, &insight.hover);
                ui.add_space(8.0);
                show_location_section(ui, "Definitions", &analysis.root, &insight.definitions, 6);
                ui.add_space(8.0);
                show_location_section(ui, "References", &analysis.root, &insight.references, 8);
            } else {
                ui.label(
                    RichText::new("Pick a line in the code view to inspect hover, definitions, and references.")
                        .monospace()
                        .color(DIM),
                );
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("Diagnostics").strong().color(SOFT));
            ui.add_space(6.0);
            if analysis.diagnostics.is_empty() {
                let copy = if matches!(analysis.status, LspAnalysisStatus::Ready) {
                    "No diagnostics reported for the current file."
                } else {
                    "Diagnostics are not available for the current file."
                };
                ui.label(RichText::new(copy).monospace().color(DIM));
            } else {
                for diagnostic in analysis.diagnostics.iter().take(6) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} L{}:{}",
                                diagnostic_severity_label(diagnostic.severity),
                                diagnostic.line,
                                diagnostic.column
                            ))
                            .monospace()
                            .color(diagnostic_severity_color(diagnostic.severity)),
                        );
                        ui.label(RichText::new(&diagnostic.message).color(SOFT));
                        if let Some(source) = &diagnostic.source {
                            ui.label(RichText::new(format!("({source})")).monospace().color(DIM));
                        }
                    });
                }
                if analysis.diagnostics.len() > 6 {
                    ui.label(
                        RichText::new(format!(
                            "{} more diagnostics hidden",
                            analysis.diagnostics.len() - 6
                        ))
                        .monospace()
                        .color(DIM),
                    );
                }
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("Symbols").strong().color(SOFT));
            ui.add_space(6.0);
            if analysis.symbols.is_empty() {
                ui.label(
                    RichText::new("No document symbols were returned for this file.")
                        .monospace()
                        .color(DIM),
                );
            } else {
                let mut remaining = 16usize;
                for symbol in &analysis.symbols {
                    if remaining == 0 {
                        break;
                    }
                    show_document_symbol(ui, symbol, 0, &mut remaining);
                }
                if remaining == 0 {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Outline truncated to the first 16 symbols.")
                            .monospace()
                            .color(DIM),
                    );
                }
            }
        });
    }

    fn show_tests_tab(
        &mut self,
        ui: &mut Ui,
        detail: &DetailPanelState,
        passing: u16,
        failed: u16,
    ) {
        let pending = detail
            .tests
            .iter()
            .filter(|test| !matches!(test.status.as_str(), "pass" | "fail"))
            .count() as u16;
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                for test in &detail.tests {
                    let color = match test.status.as_str() {
                        "pass" => LIME,
                        "fail" => ROSE,
                        _ => ORANGE,
                    };
                    let rect = badge_rect(ui, vec2(18.0, 6.0));
                    ui.painter().rect_filled(rect, Rounding::same(2.0), color);
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("{passing}/{} passing", detail.tests.len()))
                        .strong()
                        .color(SOFT),
                );
                ui.label(
                    RichText::new(if failed > 0 {
                        format!("{failed} failed")
                    } else if pending > 0 {
                        format!("{pending} pending")
                    } else {
                        "all green".into()
                    })
                    .color(if failed > 0 {
                        ROSE
                    } else if pending > 0 {
                        ORANGE
                    } else {
                        LIME
                    }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("↺ Show Paths", CYAN)).clicked() {
                        self.dispatch_action("generate-tests");
                    }
                    if ui.add(chip_button("▶ Run Checks", LIME)).clicked() {
                        self.dispatch_action("run-all-tests");
                    }
                });
            });
        });

        ui.add_space(8.0);
        for test in &detail.tests {
            self.test_row(ui, test);
            ui.add_space(6.0);
        }

        if detail.generated_tests_visible {
            ui.add_space(8.0);
            panel_card(ui, tint(CYAN, 0.08), Some(tint(CYAN, 0.22)), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Changed Paths").color(CYAN).strong());
                    chip(ui, &format!("{}", detail.generated_tests.len()), CYAN);
                });
                ui.add_space(8.0);
                if detail.generated_tests.is_empty() {
                    ui.label(
                        RichText::new("No modified or untracked paths detected.")
                            .monospace()
                            .color(DIM),
                    );
                } else {
                    for generated in &detail.generated_tests {
                        ui.horizontal(|ui| {
                            chip(ui, "+", CYAN);
                            ui.label(RichText::new(generated).monospace().color(SOFT));
                        });
                    }
                }
            });
        }
    }

    fn test_row(&mut self, ui: &mut Ui, test: &DashboardTest) {
        let expanded = self.expanded_test == Some(test.id);
        let status_color = if test.status == "pass" {
            LIME
        } else if test.status == "fail" {
            ROSE
        } else if test.status == "warn" {
            ORANGE
        } else {
            DIM
        };

        Frame::none()
            .fill(if expanded {
                tint(status_color, 0.08)
            } else {
                CARD
            })
            .stroke(Stroke::new(1.0, BORDER))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                let response = ui
                    .horizontal(|ui| {
                        ui.label(
                            RichText::new(if test.status == "pass" {
                                "✓"
                            } else if test.status == "fail" {
                                "✗"
                            } else if test.status == "warn" {
                                "⚠"
                            } else {
                                "◌"
                            })
                            .color(status_color)
                            .strong(),
                        );
                        ui.label(RichText::new(&test.name).monospace().color(SOFT));
                        if let Some(duration) = &test.duration {
                            ui.label(RichText::new(duration).monospace().color(DIM));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(chip_button("↺ Refresh", CYAN)).clicked() {
                                self.dispatch_action("sync-workspace");
                            }
                            if ui.add(chip_button("▶ Re-run", VIOLET)).clicked() {
                                self.dispatch_action("run-all-tests");
                            }
                        });
                    })
                    .response;

                if response.clicked() {
                    self.expanded_test = if expanded { None } else { Some(test.id) };
                }

                if expanded {
                    ui.add_space(8.0);
                    if let Some(lines) = &test.code {
                        self.test_code_preview(ui, &test.file, lines);
                        ui.add_space(8.0);
                    }

                    if let Some(error) = &test.error {
                        panel_card(ui, tint(ROSE, 0.10), Some(tint(ROSE, 0.22)), |ui| {
                            ui.label(
                                RichText::new("Error Output")
                                    .monospace()
                                    .color(ROSE)
                                    .strong(),
                            );
                            ui.add_space(4.0);
                            ui.label(RichText::new(error).monospace().color(ROSE));
                        });
                        ui.add_space(8.0);
                    }

                    if let Some(analysis) = &test.ai_analysis {
                        panel_card(ui, tint(VIOLET, 0.08), Some(tint(VIOLET, 0.20)), |ui| {
                            ui.label(RichText::new("Check Summary").color(VIOLET).strong());
                            ui.add_space(4.0);
                            ui.label(RichText::new(analysis).monospace().color(SOFT));
                            if let Some(fix) = &test.fix {
                                ui.add_space(8.0);
                                panel_card(ui, tint(CYAN, 0.08), Some(tint(CYAN, 0.20)), |ui| {
                                    ui.label(RichText::new("Notes").color(CYAN).strong());
                                    ui.add_space(4.0);
                                    ui.label(RichText::new(fix).monospace().color(CYAN));
                                });
                            }
                        });
                        ui.add_space(8.0);
                    }

                    if let Some(asserts) = &test.asserts {
                        panel_card(ui, tint(LIME, 0.06), Some(tint(LIME, 0.16)), |ui| {
                            for assertion in asserts {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("✓").color(LIME));
                                    ui.label(RichText::new(assertion).monospace().color(MUTED));
                                });
                            }
                        });
                    }
                }
            });
    }

    fn test_code_preview(&mut self, ui: &mut Ui, file: &str, lines: &[TestCodeLine]) {
        panel_card(ui, SURFACE, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(file).monospace().color(DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(chip_button("✎ Edit", MUTED));
                });
            });
            ui.add_space(6.0);
            for line in lines {
                Frame::none()
                    .fill(if line.hl == Some(true) {
                        tint(ROSE, 0.08)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .inner_margin(Margin::symmetric(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:>3}", line.n))
                                    .monospace()
                                    .color(DIM),
                            );
                            ui.label(RichText::new(&line.t).monospace().color(SOFT));
                        });
                    });
            }
        });
    }

    fn show_debug_tab(&mut self, ui: &mut Ui, detail: &DetailPanelState) {
        if detail.debug_session.active {
            self.debugger_panel(ui, &detail.debug_session);
            ui.add_space(8.0);
            panel_card(ui, CARD, Some(BORDER), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Source · {} · Paused at line {}",
                        detail.debug_session.source_file, detail.debug_session.paused_line
                    ))
                    .monospace()
                    .color(DIM),
                );
            });
            ui.add_space(8.0);
            for line in detail
                .code_lines
                .iter()
                .filter(|line| (20..=30).contains(&line.num))
            {
                self.code_line_row(
                    ui,
                    line,
                    self.breakpoints.contains(&line.num),
                    line.num == detail.debug_session.paused_line,
                    self.current_code_focus_line() == Some(line.num as u32),
                );
            }
        } else {
            panel_card(ui, CARD, Some(BORDER), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    ui.label(RichText::new("⊙").size(26.0).color(ROSE));
                    ui.label(
                        RichText::new("No debugger integration configured")
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new(
                            "This repository currently exposes git and check state, but no interactive debugger adapter.",
                        )
                            .color(DIM),
                    );
                    ui.add_space(8.0);
                    if ui.add(chip_button("↺ Refresh Workspace", CYAN)).clicked() {
                        self.dispatch_action("sync-workspace");
                    }
                });
            });
        }
    }

    fn debugger_panel(&mut self, ui: &mut Ui, session: &DebugSession) {
        panel_card(ui, tint(GOLD, 0.08), Some(tint(GOLD, 0.22)), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Debugger Paused").strong().color(GOLD));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("■ Stop", ROSE)).clicked() {
                        self.dispatch_action("stop-debug");
                    }
                    ui.add(chip_button("↑ Step Out", MUTED));
                    ui.add(chip_button("↓ Step In", MUTED));
                    ui.add(chip_button("⤵ Step Over", MUTED));
                    ui.add(chip_button("▶ Continue", LIME));
                });
            });
        });

        ui.add_space(8.0);
        ui.columns(2, |columns| {
            panel_card(&mut columns[0], CARD, Some(BORDER), |ui| {
                ui.label(RichText::new("Call Stack").monospace().color(DIM).strong());
                ui.add_space(6.0);
                for frame in &session.frames {
                    panel_card(ui, tint(GOLD, 0.08), Some(tint(GOLD, 0.16)), |ui| {
                        ui.label(
                            RichText::new(format!("{}:{}", frame.file, frame.line))
                                .monospace()
                                .color(VIOLET),
                        );
                        ui.label(RichText::new(&frame.fn_name).monospace().color(SOFT));
                    });
                }
            });

            panel_card(&mut columns[1], CARD, Some(BORDER), |ui| {
                ui.label(RichText::new("Variables").monospace().color(DIM).strong());
                ui.add_space(6.0);
                for scope in &session.scopes {
                    ui.label(RichText::new(&scope.name).color(DIM));
                    ui.add_space(4.0);
                    for variable in &scope.vars {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&variable.name).monospace().color(CYAN));
                            ui.label(RichText::new(&variable.value).monospace().color(
                                if variable.changed == Some(true) {
                                    GOLD
                                } else {
                                    SOFT
                                },
                            ));
                            if variable.changed == Some(true) {
                                ui.label(RichText::new("◆").color(GOLD));
                            }
                        });
                    }
                    ui.add_space(8.0);
                }
            });
        });

        ui.add_space(8.0);
        panel_card(ui, SURFACE, Some(BORDER), |ui| {
            ui.label(
                RichText::new("Debug Console")
                    .monospace()
                    .color(DIM)
                    .strong(),
            );
            ui.add_space(6.0);
            for line in &session.console_lines {
                let color = match line.r#type.as_str() {
                    "error" => ROSE,
                    "warn" => ORANGE,
                    "result" => CYAN,
                    _ => MUTED,
                };
                let prefix = match line.r#type.as_str() {
                    "input" => ">",
                    "result" => "←",
                    _ => "⚠",
                };
                ui.label(
                    RichText::new(format!("{prefix} {}", line.text))
                        .monospace()
                        .color(color),
                );
            }
            ui.add_space(8.0);
            Frame::none()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("› Evaluate expression…")
                            .monospace()
                            .color(DIM),
                    );
                });
        });
    }

    fn show_coverage_tab(&mut self, ui: &mut Ui, coverage: &CoverageSummary) {
        if coverage.files.is_empty() {
            panel_card(ui, CARD, Some(BORDER), |ui| {
                ui.label(RichText::new("Coverage").monospace().color(DIM).strong());
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        coverage
                            .analysis
                            .first()
                            .map(|item| item.desc.as_str())
                            .unwrap_or("No coverage data available."),
                    )
                    .monospace()
                    .color(SOFT),
                );
            });
            return;
        }

        ui.columns(4, |columns| {
            coverage_stat(&mut columns[0], "Statements", coverage.statements, LIME);
            coverage_stat(&mut columns[1], "Branches", coverage.branches, ORANGE);
            coverage_stat(&mut columns[2], "Functions", coverage.functions, LIME);
            coverage_stat(&mut columns[3], "Lines", coverage.lines, ORANGE);
        });
        ui.add_space(8.0);

        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Coverage Heatmap")
                        .monospace()
                        .color(DIM)
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("■ n/a").color(DIM));
                    ui.label(RichText::new("■ uncovered").color(ROSE));
                    ui.label(RichText::new("■ covered").color(LIME));
                });
            });
            ui.add_space(8.0);
            for file in &coverage.files {
                coverage_file(ui, file);
                ui.add_space(8.0);
            }
        });

        ui.add_space(8.0);
        panel_card(ui, tint(VIOLET, 0.08), Some(tint(VIOLET, 0.20)), |ui| {
            ui.label(RichText::new("Coverage Notes").color(VIOLET).strong());
            ui.add_space(6.0);
            for item in &coverage.analysis {
                coverage_analysis_item(ui, item, self);
            }
        });
    }

    fn show_review_tab(&mut self, ui: &mut Ui, detail: &DetailPanelState, open_reviews: usize) {
        panel_card(ui, tint(GOLD, 0.08), Some(tint(GOLD, 0.20)), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("◎").size(18.0).color(GOLD));
                ui.label(
                    RichText::new(if !detail.workspace.github_connected {
                        "GitHub Unavailable"
                    } else if open_reviews > 0 {
                        "Review Action Needed"
                    } else if detail.reviews.is_empty() {
                        "No Active Review"
                    } else {
                        "Review Clean"
                    })
                    .strong()
                    .color(GOLD),
                );
                chip(ui, &format!("Reviewer · {}", detail.reviewer), MUTED);
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(if !detail.workspace.github_connected {
                    "gh CLI is unavailable or not authenticated for this repository.".into()
                } else if detail.reviews.is_empty() {
                    "No open pull request or review item was found for the current workspace."
                        .into()
                } else if open_reviews > 0 {
                    format!("{open_reviews} review item(s) still require follow-up.")
                } else {
                    "Open review items are resolved or informational only.".into()
                })
                .monospace()
                .color(SOFT),
            );
        });

        if detail.reviews.is_empty() {
            ui.add_space(8.0);
            panel_card(ui, CARD, Some(BORDER), |ui| {
                ui.label(
                    RichText::new("No review items to display.")
                        .monospace()
                        .color(DIM),
                );
            });
            return;
        }

        ui.add_space(8.0);
        for review in &detail.reviews {
            self.review_card(ui, review);
            ui.add_space(8.0);
        }
    }

    fn review_card(&mut self, ui: &mut Ui, review: &ReviewItem) {
        let tone = if review.resolved == Some(true) {
            LIME
        } else if review.severity == "critical" {
            ROSE
        } else {
            BLUE
        };

        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                chip(
                    ui,
                    if review.resolved == Some(true) {
                        "resolved"
                    } else {
                        &review.severity
                    },
                    tone,
                );
                ui.label(
                    RichText::new(if review.line == 0 {
                        review.file.clone()
                    } else {
                        format!("{}:{}", review.file, review.line)
                    })
                    .monospace()
                    .color(SOFT),
                );
            });
            ui.add_space(6.0);
            ui.label(RichText::new(&review.comment).monospace().color(SOFT));
            ui.add_space(6.0);
            ui.label(RichText::new(&review.fix).monospace().color(tone));

            if review.resolved != Some(true) {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(chip_button("◎ Refresh GitHub", CYAN)).clicked() {
                        self.dispatch_action("request-review");
                    }
                    if ui.add(chip_button("▶ Run Checks", LIME)).clicked() {
                        self.dispatch_action("run-all-tests");
                    }
                });
            }
        });
    }

    fn show_workspace_tab(&mut self, ui: &mut Ui, detail: &DetailPanelState) {
        let repo = &detail.workspace.repository;
        let blocked_issues = detail
            .workspace
            .issues
            .iter()
            .filter(|issue| issue.status == "blocked")
            .count();
        let ready_prs = detail
            .workspace
            .pull_requests
            .iter()
            .filter(|pr| matches!(pr.status.as_str(), "review" | "approved"))
            .count();

        panel_card(ui, tint(BLUE, 0.08), Some(tint(BLUE, 0.20)), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("⑂").size(18.0).color(BLUE));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&repo.name).strong().color(TEXT));
                    ui.label(
                        RichText::new(format!("{} · {}", repo.remote, repo.root))
                            .monospace()
                            .color(MUTED),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("◎ Refresh GitHub", BLUE)).clicked() {
                        self.dispatch_action("request-review");
                    }
                    if ui.add(chip_button("↺ Refresh Git", CYAN)).clicked() {
                        self.dispatch_action("sync-workspace");
                    }
                });
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                chip(ui, &detail.workspace.source_label, BLUE);
                chip(
                    ui,
                    if detail.workspace.git_connected {
                        "git live"
                    } else {
                        "git unavailable"
                    },
                    if detail.workspace.git_connected {
                        LIME
                    } else {
                        ROSE
                    },
                );
                chip(
                    ui,
                    if detail.workspace.github_connected {
                        "gh live"
                    } else {
                        "gh unavailable"
                    },
                    if detail.workspace.github_connected {
                        LIME
                    } else {
                        ORANGE
                    },
                );
                chip(ui, &format!("branch {}", repo.current_branch), ORANGE);
                chip(
                    ui,
                    &format!("version {} → {}", repo.version, repo.next_version),
                    VIOLET,
                );
                chip(ui, &format!("dirty {}", repo.dirty_files), ROSE);
                chip(ui, &format!("staged {}", repo.staged_files), LIME);
                chip(ui, &format!("ahead {}", repo.ahead), CYAN);
                chip(ui, &format!("behind {}", repo.behind), GOLD);
                chip(ui, &format!("last sync {}", repo.last_sync), MUTED);
            });
            ui.add_space(10.0);
            ui.columns(4, |columns| {
                summary_metric(
                    &mut columns[0],
                    "Branches",
                    &detail.workspace.branches.len().to_string(),
                    CYAN,
                );
                summary_metric(
                    &mut columns[1],
                    "Blocked",
                    &blocked_issues.to_string(),
                    if blocked_issues > 0 { ROSE } else { LIME },
                );
                summary_metric(&mut columns[2], "PR Ready", &ready_prs.to_string(), BLUE);
                summary_metric(
                    &mut columns[3],
                    "Milestones",
                    &detail.workspace.milestones.len().to_string(),
                    ORANGE,
                );
            });
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Workspace Switcher")
                        .monospace()
                        .strong()
                        .color(DIM),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("Open Project…", BLUE)).clicked() {
                        self.open_project_picker();
                    }
                });
            });
            ui.add_space(8.0);
            if self.recent_workspaces.entries().is_empty() {
                ui.label(
                    RichText::new("No recent workspaces yet.")
                        .monospace()
                        .color(DIM),
                );
            } else {
                let current_root = self
                    .current_workspace_root()
                    .map(|path| path.display().to_string());
                let entries = self.recent_workspaces.entries().to_vec();
                let pinned_count = entries.iter().filter(|entry| entry.pinned).count();
                let missing_count = entries.iter().filter(|entry| !entry.exists()).count();
                ui.horizontal_wrapped(|ui| {
                    chip(ui, &format!("{} saved", entries.len()), BLUE);
                    chip(ui, &format!("{} pinned", pinned_count), CYAN);
                    if missing_count > 0 {
                        chip(ui, &format!("{} missing", missing_count), ROSE);
                    }
                });
                ui.add_space(8.0);
                for entry in entries {
                    workspace_manager_entry(ui, &entry, current_root.as_deref(), |action| {
                        match action {
                            WorkspaceEntryAction::Switch => {
                                self.switch_to_recent_workspace(&entry.path);
                            }
                            WorkspaceEntryAction::TogglePin => {
                                self.toggle_workspace_pin(&entry.path);
                            }
                            WorkspaceEntryAction::Forget => {
                                self.forget_workspace(&entry.path);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    if ui.add(chip_button("Prune Missing", ROSE)).clicked() {
                        self.prune_missing_workspaces();
                    }
                    if ui.add(chip_button("Clear All", MUTED)).clicked() {
                        self.clear_recent_workspaces();
                    }
                });
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Milestones").monospace().strong().color(DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(chip_button("▶ Run Checks", LIME)).clicked() {
                        self.dispatch_action("run-all-tests");
                    }
                });
            });
            ui.add_space(8.0);
            for milestone in &detail.workspace.milestones {
                workspace_milestone_row(ui, milestone);
                ui.add_space(6.0);
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("Branches").monospace().strong().color(DIM));
            ui.add_space(8.0);
            for branch in &detail.workspace.branches {
                self.workspace_branch_row(ui, branch);
                ui.add_space(6.0);
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("Issue Queue").monospace().strong().color(DIM));
            ui.add_space(8.0);
            if detail.workspace.issues.is_empty() {
                ui.label(
                    RichText::new("No open issues found via gh.")
                        .monospace()
                        .color(DIM),
                );
            } else {
                for issue in &detail.workspace.issues {
                    self.workspace_issue_row(ui, issue);
                    ui.add_space(6.0);
                }
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(RichText::new("PR Stack").monospace().strong().color(DIM));
            ui.add_space(8.0);
            if detail.workspace.pull_requests.is_empty() {
                ui.label(
                    RichText::new("No open pull requests found via gh.")
                        .monospace()
                        .color(DIM),
                );
            } else {
                for pr in &detail.workspace.pull_requests {
                    self.workspace_pr_row(ui, pr);
                    ui.add_space(6.0);
                }
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(
                RichText::new("Recent Commits")
                    .monospace()
                    .strong()
                    .color(DIM),
            );
            ui.add_space(8.0);
            if detail.workspace.recent_commits.is_empty() {
                ui.label(
                    RichText::new("No recent commits available.")
                        .monospace()
                        .color(DIM),
                );
            } else {
                for commit in &detail.workspace.recent_commits {
                    panel_card(ui, tint(CYAN, 0.03), Some(BORDER), |ui| {
                        ui.horizontal(|ui| {
                            chip(ui, &commit.short_sha, CYAN);
                            ui.label(RichText::new(&commit.summary).monospace().color(SOFT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}",
                                        commit.author, commit.relative_time
                                    ))
                                    .monospace()
                                    .color(DIM),
                                );
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
            }
        });
    }

    fn workspace_branch_row(&mut self, ui: &mut Ui, branch: &WorkspaceBranch) {
        let tone = workspace_status_color(&branch.status);
        panel_card(ui, tint(tone, 0.06), Some(tint(tone, 0.18)), |ui| {
            ui.horizontal(|ui| {
                chip(
                    ui,
                    if branch.current {
                        "current"
                    } else {
                        &branch.status
                    },
                    if branch.current { CYAN } else { tone },
                );
                ui.label(RichText::new(&branch.name).monospace().color(SOFT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("ahead {} / behind {}", branch.ahead, branch.behind))
                            .monospace()
                            .color(DIM),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(upstream) = &branch.upstream {
                    chip(ui, &format!("upstream {}", upstream), ORANGE);
                } else {
                    chip(ui, "no upstream", MUTED);
                }
                chip(ui, &format!("tip {}", branch.tip), BLUE);
            });
        });
    }

    fn workspace_issue_row(&mut self, ui: &mut Ui, issue: &WorkspaceIssue) {
        let tone = workspace_status_color(&issue.status);
        panel_card(ui, tint(tone, 0.05), Some(BORDER), |ui| {
            ui.horizontal(|ui| {
                chip(ui, &issue.priority, priority_color(&issue.priority));
                chip(ui, &issue.status, tone);
                ui.label(
                    RichText::new(format!("{} {}", issue.id, issue.title))
                        .monospace()
                        .color(SOFT),
                );
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if issue.assignees.is_empty() {
                    chip(ui, "unassigned", MUTED);
                } else {
                    chip(
                        ui,
                        &format!("assignees {}", issue.assignees.join(", ")),
                        MUTED,
                    );
                }
                for label in issue.labels.iter().take(3) {
                    chip(ui, label, BLUE);
                }
            });
            if matches!(issue.status.as_str(), "blocked" | "in_progress") {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if issue.status == "blocked"
                        && ui.add(chip_button("↺ Sync Context", CYAN)).clicked()
                    {
                        self.dispatch_action("sync-workspace");
                    }
                });
            }
        });
    }

    fn workspace_pr_row(&mut self, ui: &mut Ui, pr: &WorkspacePullRequest) {
        let tone = workspace_status_color(&pr.status);
        panel_card(ui, tint(tone, 0.05), Some(tint(tone, 0.18)), |ui| {
            ui.horizontal(|ui| {
                chip(ui, &pr.status, tone);
                ui.label(
                    RichText::new(format!("{} {}", pr.id, pr.title))
                        .monospace()
                        .color(SOFT),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&pr.updated_at).monospace().color(DIM));
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                chip(ui, &format!("branch {}", pr.branch), ORANGE);
                chip(
                    ui,
                    &format!("checks {}/{}", pr.checks_passed, pr.checks_total),
                    if pr.checks_passed == pr.checks_total {
                        LIME
                    } else {
                        ROSE
                    },
                );
                chip(ui, &format!("reviewers {}", pr.reviewers.join(", ")), BLUE);
            });
            if matches!(pr.status.as_str(), "draft" | "review") {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(chip_button("◎ Refresh GitHub", BLUE)).clicked() {
                        self.dispatch_action("request-review");
                    }
                    if ui.add(chip_button("▶ Run Checks", LIME)).clicked() {
                        self.dispatch_action("run-all-tests");
                    }
                });
            }
        });
    }

    fn show_cicd_tab(&mut self, ui: &mut Ui, detail: &DetailPanelState) {
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(
                RichText::new(if detail.pipeline.run_number == 0 {
                    "Pipeline · not run yet".into()
                } else {
                    format!("Pipeline · Run #{}", detail.pipeline.run_number)
                })
                .monospace()
                .color(DIM)
                .strong(),
            );
            ui.add_space(8.0);
            for step in &detail.pipeline.steps {
                pipeline_step(ui, step);
                ui.add_space(4.0);
            }
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(
                RichText::new("Check Results")
                    .monospace()
                    .color(DIM)
                    .strong(),
            );
            ui.add_space(8.0);
            ui.columns(4, |columns| {
                summary_metric(
                    &mut columns[0],
                    "Total",
                    &detail.pipeline.totals.total.to_string(),
                    MUTED,
                );
                summary_metric(
                    &mut columns[1],
                    "Passed",
                    &detail.pipeline.totals.passed.to_string(),
                    LIME,
                );
                summary_metric(
                    &mut columns[2],
                    "Failed",
                    &detail.pipeline.totals.failed.to_string(),
                    ROSE,
                );
                summary_metric(
                    &mut columns[3],
                    "Coverage",
                    &if detail.coverage.files.is_empty() {
                        "n/a".to_string()
                    } else {
                        format!("{}%", detail.pipeline.totals.coverage)
                    },
                    CYAN,
                );
            });
        });

        ui.add_space(8.0);
        panel_card(ui, CARD, Some(BORDER), |ui| {
            ui.label(
                RichText::new("Remote / Preview")
                    .monospace()
                    .color(DIM)
                    .strong(),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("▲").color(BLUE));
                if detail.pipeline.deploy_url == "no remote" {
                    ui.label(
                        RichText::new("No git remote configured")
                            .monospace()
                            .color(DIM),
                    );
                } else {
                    ui.label(
                        RichText::new(&detail.pipeline.deploy_url)
                            .monospace()
                            .underline()
                            .color(BLUE),
                    );
                }
            });
            ui.label(
                RichText::new(format!("Preview status · {}", detail.pipeline.deploy_age))
                    .color(DIM),
            );
        });
    }
}

impl eframe::App for NexusDesktopApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(250));
        self.tick_agent_backend();

        let state = self.dashboard.clone();

        self.show_top_bar(ctx, &state);
        self.show_error_banner(ctx);
        self.show_agent_panel(ctx);
        self.show_prompt_bar(ctx);

        let selected_task = self.selected_task(&state).cloned();
        let passing_tests = state
            .detail
            .tests
            .iter()
            .filter(|test| test.status == "pass")
            .count() as u16;
        let failed_tests = state
            .detail
            .tests
            .iter()
            .filter(|test| test.status == "fail")
            .count() as u16;

        SidePanel::right("desktop_detail_panel")
            .default_width(430.0)
            .min_width(340.0)
            .frame(Frame::none().fill(SURFACE))
            .show(ctx, |ui| {
                if let Some(task) = selected_task.as_ref() {
                    if task.id == state.selected_task_id {
                        self.show_detail_panel(ui, &state.detail, (passing_tests, failed_tests));
                    } else {
                        self.show_task_spotlight(ui, task);
                    }
                }
            });

        CentralPanel::default()
            .frame(Frame::none().fill(BG).inner_margin(Margin::same(10.0)))
            .show(ctx, |ui| {
                self.show_graph(ui, &state);
            });

        paint_window_frame(ctx);
    }
}

fn configure_theme(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(10.0, 6.0);
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = SURFACE;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = CARD;
    style.visuals.faint_bg_color = ELEVATED;
    style.visuals.widgets.noninteractive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.bg_fill = CARD;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    style.visuals.widgets.hovered.bg_fill = ELEVATED;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_LIT);
    style.visuals.widgets.active.bg_fill = tint(CYAN, 0.12);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, CYAN);
    style.visuals.selection.bg_fill = tint(VIOLET, 0.20);
    style.visuals.selection.stroke = Stroke::new(1.0, VIOLET);
    ctx.set_style(style);
}

fn window_controls(ui: &mut Ui, ctx: &Context, is_maximized: bool) {
    let _ = panel_card(ui, CARD, Some(BORDER), |ui| {
        ui.horizontal(|ui| {
            if chrome_button(ui, "×", ROSE).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            if chrome_button(ui, "−", ORANGE).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            if chrome_button(ui, if is_maximized { "❐" } else { "□" }, CYAN).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
            }
        });
    });
}

fn chrome_button(ui: &mut Ui, label: &str, color: Color32) -> egui::Response {
    ui.add_sized(
        [24.0, 24.0],
        Button::new(RichText::new(label).monospace().size(12.0).color(color))
            .fill(tint(color, 0.10))
            .stroke(Stroke::new(1.0, tint(color, 0.24)))
            .rounding(Rounding::same(7.0)),
    )
}

fn paint_window_frame(ctx: &Context) {
    let rect = ctx.input(|input| input.screen_rect());
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::new("desktop_window_frame"),
    ));
    painter.rect_stroke(
        rect.shrink(0.5),
        Rounding::same(14.0),
        Stroke::new(1.0, tint(BORDER_LIT, 0.85)),
    );
}

fn draw_canvas_background(painter: &egui::Painter, canvas_rect: Rect) {
    painter.rect_filled(canvas_rect, Rounding::same(16.0), BG);

    let grid_color = tint(BORDER, 0.20);
    let step = 40.0;

    let mut x = canvas_rect.left();
    while x <= canvas_rect.right() {
        painter.line_segment(
            [pos2(x, canvas_rect.top()), pos2(x, canvas_rect.bottom())],
            Stroke::new(1.0, grid_color),
        );
        x += step;
    }

    let mut y = canvas_rect.top();
    while y <= canvas_rect.bottom() {
        painter.line_segment(
            [pos2(canvas_rect.left(), y), pos2(canvas_rect.right(), y)],
            Stroke::new(1.0, grid_color),
        );
        y += step;
    }
}

fn draw_connection(
    painter: &egui::Painter,
    task_rects: &HashMap<String, Rect>,
    connection: &DashboardConnection,
) {
    let Some(from) = task_rects.get(&connection.from) else {
        return;
    };
    let Some(to) = task_rects.get(&connection.to) else {
        return;
    };

    let color = match connection.state.as_str() {
        "done" => CYAN,
        "active" => VIOLET,
        _ => tint(DIM, 0.4),
    };

    let start = pos2(from.right(), from.center().y);
    let end = pos2(to.left(), to.center().y);
    let gap = (end.x - start.x).max(50.0);
    let control_1 = pos2(start.x + gap * 0.4, start.y);
    let control_2 = pos2(end.x - gap * 0.4, end.y);
    let points = cubic_bezier_points(start, control_1, control_2, end, 28);

    painter.add(egui::Shape::line(
        points.clone(),
        Stroke::new(
            if connection.state == "active" {
                2.0
            } else {
                1.5
            },
            color,
        ),
    ));

    if connection.state == "active" {
        if let Some(mid) = points.get(points.len() / 2) {
            painter.circle_filled(*mid, 3.5, CYAN);
        }
    }
}

fn draw_task_card(painter: &egui::Painter, rect: Rect, task: &DashboardTask, selected: bool) {
    let status_color = status_color(&task.status);
    let agent_color = agent_color(&task.agent);
    let fill = if selected { ELEVATED } else { CARD };

    painter.rect_filled(rect, Rounding::same(14.0), fill);
    painter.rect_stroke(
        rect,
        Rounding::same(14.0),
        Stroke::new(
            if selected { 1.4 } else { 1.0 },
            if selected { status_color } else { BORDER },
        ),
    );
    painter.rect_filled(
        Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 3.0)),
        Rounding::same(14.0),
        if task.status == "running" {
            status_color
        } else {
            tint(status_color, 0.60)
        },
    );

    let circle_center = pos2(rect.left() + 22.0, rect.top() + 24.0);
    painter.circle_stroke(circle_center, 10.0, Stroke::new(2.0, status_color));
    painter.circle_filled(circle_center, 4.0, status_color);

    painter.text(
        pos2(rect.left() + 40.0, rect.top() + 16.0),
        Align2::LEFT_TOP,
        &task.title,
        FontId::new(15.0, FontFamily::Proportional),
        if task.status == "queued" { MUTED } else { TEXT },
    );
    painter.text(
        pos2(rect.left() + 40.0, rect.top() + 38.0),
        Align2::LEFT_TOP,
        &task.desc,
        FontId::monospace(11.0),
        MUTED,
    );

    let badge_rect = Rect::from_min_size(
        pos2(rect.right() - 34.0, rect.top() + 14.0),
        vec2(20.0, 20.0),
    );
    painter.rect_filled(badge_rect, Rounding::same(6.0), tint(agent_color, 0.20));
    painter.rect_stroke(
        badge_rect,
        Rounding::same(6.0),
        Stroke::new(1.0, tint(agent_color, 0.35)),
    );
    painter.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        task.agent.chars().next().unwrap_or('?').to_string(),
        FontId::monospace(11.0),
        agent_color,
    );

    let mut cursor_y = rect.top() + 60.0;
    if let Some(git) = &task.git {
        painter.text(
            pos2(rect.left() + 14.0, cursor_y),
            Align2::LEFT_TOP,
            format!("⑂ {}", git.branch),
            FontId::monospace(10.0),
            SOFT,
        );
        cursor_y += 18.0;
    }

    if let Some(snapshot) = &task.ts {
        let snapshot_rect = Rect::from_min_size(
            pos2(rect.left() + 12.0, cursor_y),
            vec2(rect.width() - 24.0, 24.0),
        );
        painter.rect_filled(
            snapshot_rect,
            Rounding::same(6.0),
            tint(if snapshot.fail > 0 { ROSE } else { LIME }, 0.10),
        );
        painter.text(
            pos2(snapshot_rect.left() + 8.0, snapshot_rect.top() + 6.0),
            Align2::LEFT_TOP,
            format!(
                "{} {} pass{} {}",
                if snapshot.fail > 0 { "◆" } else { "✓" },
                snapshot.pass,
                if snapshot.fail > 0 {
                    format!(" · {} fail", snapshot.fail)
                } else {
                    String::new()
                },
                if snapshot.cov == 0 {
                    "cov n/a".into()
                } else {
                    format!("cov {}%", snapshot.cov)
                }
            ),
            FontId::monospace(10.0),
            if snapshot.fail > 0 { ROSE } else { LIME },
        );
        cursor_y += 32.0;
    }

    if let Some(live) = &task.live {
        for metric in live.iter().take(2) {
            painter.text(
                pos2(rect.left() + 14.0, cursor_y),
                Align2::LEFT_TOP,
                &metric.label,
                FontId::monospace(9.0),
                DIM,
            );
            painter.text(
                pos2(rect.left() + 14.0, cursor_y + 12.0),
                Align2::LEFT_TOP,
                &metric.value,
                FontId::new(14.0, FontFamily::Proportional),
                parse_hex(&metric.color).unwrap_or(status_color),
            );
            if let Some(spark) = &metric.spark {
                let spark_rect = Rect::from_min_size(
                    pos2(rect.left() + 72.0, cursor_y + 14.0),
                    vec2(rect.width() - 90.0, 16.0),
                );
                draw_sparkline(
                    painter,
                    spark_rect,
                    spark,
                    parse_hex(&metric.color).unwrap_or(status_color),
                );
            }
            cursor_y += 34.0;
        }
    }

    if task.status != "queued" {
        let progress = task
            .progress
            .or(task.target_progress)
            .unwrap_or(if task.status == "done" { 100 } else { 0 }) as f32
            / 100.0;
        let track = Rect::from_min_size(
            pos2(rect.left(), rect.bottom() - 4.0),
            vec2(rect.width(), 4.0),
        );
        painter.rect_filled(track, Rounding::same(3.0), tint(status_color, 0.12));
        painter.rect_filled(
            Rect::from_min_size(track.min, vec2(track.width() * progress, track.height())),
            Rounding::same(3.0),
            status_color,
        );
    }
}

fn draw_sparkline(painter: &egui::Painter, rect: Rect, data: &[u16], color: Color32) {
    if data.is_empty() {
        return;
    }

    let min = *data.iter().min().unwrap_or(&0) as f32;
    let max = *data.iter().max().unwrap_or(&1) as f32;
    let range = (max - min).max(1.0);

    let points = data
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let t = if data.len() > 1 {
                index as f32 / (data.len() - 1) as f32
            } else {
                0.0
            };
            pos2(
                rect.left() + rect.width() * t,
                rect.bottom() - (((*value as f32 - min) / range) * rect.height()),
            )
        })
        .collect::<Vec<_>>();

    painter.add(egui::Shape::line(points, Stroke::new(1.2, color)));
}

fn cubic_bezier_points(start: Pos2, c1: Pos2, c2: Pos2, end: Pos2, segments: usize) -> Vec<Pos2> {
    (0..=segments)
        .map(|index| {
            let t = index as f32 / segments as f32;
            let mt = 1.0 - t;
            let x = mt.powi(3) * start.x
                + 3.0 * mt.powi(2) * t * c1.x
                + 3.0 * mt * t.powi(2) * c2.x
                + t.powi(3) * end.x;
            let y = mt.powi(3) * start.y
                + 3.0 * mt.powi(2) * t * c1.y
                + 3.0 * mt * t.powi(2) * c2.y
                + t.powi(3) * end.y;
            pos2(x, y)
        })
        .collect()
}

fn panel_card(
    ui: &mut Ui,
    fill: Color32,
    border: Option<Color32>,
    add_contents: impl FnOnce(&mut Ui),
) -> Rect {
    Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0, border.unwrap_or(BORDER)))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, add_contents)
        .response
        .rect
}

fn chip(ui: &mut Ui, label: &str, color: Color32) {
    Frame::none()
        .fill(tint(color, 0.12))
        .stroke(Stroke::new(1.0, tint(color, 0.24)))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::symmetric(6.0, 3.0))
        .show(ui, |ui| {
            ui.label(RichText::new(label).monospace().size(10.5).color(color));
        });
}

fn chip_button(label: &str, color: Color32) -> Button<'static> {
    Button::new(RichText::new(label.to_owned()).monospace().color(color))
        .fill(tint(color, 0.12))
        .stroke(Stroke::new(1.0, tint(color, 0.24)))
        .rounding(Rounding::same(8.0))
}

fn badge_rect(ui: &mut Ui, size: Vec2) -> Rect {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    rect
}

fn ring(ui: &mut Ui, value: u16, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let painter = ui.painter();
    painter.circle_stroke(
        rect.center(),
        size * 0.45,
        Stroke::new(2.4, tint(color, 0.15)),
    );
    painter.circle_stroke(rect.center(), size * 0.45, Stroke::new(2.8, color));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        value.to_string(),
        FontId::monospace(9.5),
        color,
    );
}

fn tab_button(
    ui: &mut Ui,
    active_tab: &mut DetailTab,
    tab: DetailTab,
    label: &str,
    color: Color32,
) {
    let selected = *active_tab == tab;
    let response = ui.add(
        Button::new(
            RichText::new(label.to_owned())
                .monospace()
                .color(if selected { color } else { DIM }),
        )
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, if selected { color } else { BORDER }))
        .rounding(Rounding::same(8.0)),
    );

    if response.clicked() {
        *active_tab = tab;
    }
}

fn coverage_stat(ui: &mut Ui, label: &str, value: u16, color: Color32) {
    panel_card(ui, CARD, Some(BORDER), |ui| {
        ui.vertical_centered(|ui| {
            ring(ui, value, color, 40.0);
            ui.add_space(4.0);
            ui.label(RichText::new(label).monospace().color(DIM));
        });
    });
}

fn coverage_file(ui: &mut Ui, file: &CoverageFile) {
    ui.label(RichText::new(&file.name).monospace().color(SOFT));
    ui.label(
        RichText::new(format!("{}%", file.cov))
            .strong()
            .color(if file.cov > 80 {
                LIME
            } else if file.cov > 50 {
                ORANGE
            } else {
                ROSE
            }),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for entry in &file.map {
            let color = match entry {
                Some(1) => tint(LIME, 0.50),
                Some(0) => tint(ROSE, 0.45),
                _ => tint(DIM, 0.22),
            };
            let rect = badge_rect(ui, vec2(6.0, 12.0));
            ui.painter().rect_filled(rect, Rounding::same(1.0), color);
        }
    });
    if let Some(uncov) = &file.uncov {
        ui.label(
            RichText::new(format!("Uncovered: {uncov}"))
                .monospace()
                .color(ROSE),
        );
    }
}

fn coverage_analysis_item(ui: &mut Ui, item: &CoverageAnalysisItem, app: &mut NexusDesktopApp) {
    let color = if item.priority == "high" {
        ROSE
    } else {
        ORANGE
    };
    panel_card(ui, tint(color, 0.08), Some(tint(color, 0.16)), |ui| {
        ui.horizontal(|ui| {
            chip(ui, &item.priority, color);
            ui.label(RichText::new(&item.line).monospace().color(VIOLET));
            ui.label(RichText::new(&item.desc).monospace().color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(chip_button("↺ Show Paths", CYAN)).clicked() {
                    app.dispatch_action("generate-tests");
                }
            });
        });
    });
}

fn pipeline_step(ui: &mut Ui, step: &PipelineStep) {
    let color = match step.status.as_str() {
        "pass" => LIME,
        "fail" => ROSE,
        "warn" => ORANGE,
        "running" => VIOLET,
        "queued" => MUTED,
        _ => DIM,
    };
    panel_card(
        ui,
        if step.status == "running" {
            tint(VIOLET, 0.08)
        } else if step.status == "fail" {
            tint(ROSE, 0.08)
        } else if step.status == "warn" {
            tint(ORANGE, 0.06)
        } else {
            Color32::TRANSPARENT
        },
        Some(BORDER),
        |ui| {
            ui.horizontal(|ui| {
                chip(
                    ui,
                    match step.status.as_str() {
                        "pass" => "✓",
                        "fail" => "✗",
                        "warn" => "⚠",
                        "running" => "◌",
                        "queued" => "…",
                        _ => "·",
                    },
                    color,
                );
                ui.label(
                    RichText::new(format!("{} {}", pipeline_icon(&step.icon), step.name))
                        .monospace()
                        .color(SOFT),
                );
                if let Some(detail) = &step.detail {
                    ui.label(RichText::new(detail).color(color));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&step.time).color(DIM));
                });
            });
        },
    );
}

fn summary_metric(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(value).size(20.0).strong().color(color));
        ui.label(RichText::new(label).monospace().color(DIM));
    });
}

enum WorkspaceEntryAction {
    Switch,
    TogglePin,
    Forget,
}

fn workspace_manager_entry(
    ui: &mut Ui,
    entry: &WorkspaceEntry,
    current_root: Option<&str>,
    mut on_action: impl FnMut(WorkspaceEntryAction),
) {
    let is_current = current_root.is_some_and(|current| same_workspace_path(current, &entry.path));
    let missing = !entry.exists();
    let accent = if is_current {
        CYAN
    } else if missing {
        ROSE
    } else if entry.pinned {
        VIOLET
    } else {
        BLUE
    };

    panel_card(ui, tint(accent, 0.05), Some(tint(accent, 0.18)), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    chip(ui, if is_current { "current" } else { "saved" }, accent);
                    if entry.pinned {
                        chip(ui, "pinned", VIOLET);
                    }
                    if missing {
                        chip(ui, "missing", ROSE);
                    }
                    ui.label(RichText::new(&entry.name).monospace().strong().color(TEXT));
                });
                ui.add_space(4.0);
                ui.label(RichText::new(&entry.path).monospace().color(SOFT));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(chip_button("Forget", MUTED)).clicked() {
                    on_action(WorkspaceEntryAction::Forget);
                }
                let pin_label = if entry.pinned { "Unpin" } else { "Pin" };
                if ui.add(chip_button(pin_label, VIOLET)).clicked() {
                    on_action(WorkspaceEntryAction::TogglePin);
                }
                if ui
                    .add_enabled(
                        !is_current && !missing,
                        chip_button("Switch", if is_current { DIM } else { CYAN }),
                    )
                    .clicked()
                {
                    on_action(WorkspaceEntryAction::Switch);
                }
            });
        });
    });
}

fn workspace_milestone_row(ui: &mut Ui, milestone: &WorkspaceMilestone) {
    let tone = workspace_status_color(&milestone.status);
    panel_card(ui, tint(tone, 0.05), Some(tint(tone, 0.16)), |ui| {
        ui.horizontal(|ui| {
            chip(ui, &milestone.status, tone);
            ui.label(RichText::new(&milestone.name).monospace().color(SOFT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(&milestone.eta).monospace().color(DIM));
            });
        });
        ui.add_space(8.0);
        ui.add(
            egui::ProgressBar::new(milestone.progress as f32 / 100.0)
                .fill(tone)
                .desired_width(ui.available_width())
                .text(format!("{}%", milestone.progress)),
        );
    });
}

fn test_snapshot(ui: &mut Ui, snapshot: &TaskTestSnapshot) {
    let coverage_label = if snapshot.cov == 0 {
        "cov n/a".into()
    } else {
        format!("cov {}%", snapshot.cov)
    };
    panel_card(
        ui,
        tint(if snapshot.fail > 0 { ROSE } else { LIME }, 0.08),
        Some(tint(if snapshot.fail > 0 { ROSE } else { LIME }, 0.16)),
        |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} pass", snapshot.pass))
                        .monospace()
                        .color(LIME),
                );
                if snapshot.fail > 0 {
                    ui.label(
                        RichText::new(format!("{} fail", snapshot.fail))
                            .monospace()
                            .color(ROSE),
                    );
                }
                ui.label(RichText::new(coverage_label).monospace().color(MUTED));
            });
        },
    );
}

fn metric_row(ui: &mut Ui, metric: &TaskLiveMetric) {
    panel_card(ui, CARD, Some(BORDER), |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(&metric.label).monospace().color(DIM));
            ui.label(
                RichText::new(&metric.value)
                    .strong()
                    .color(parse_hex(&metric.color).unwrap_or(CYAN)),
            );
        });
    });
}

fn pipeline_icon(icon: &str) -> &'static str {
    match icon {
        "git" => "⑂",
        "gh" => "◎",
        "pkg" => "□",
        "ts" => "⬡",
        "lint" => "✎",
        "test" => "◆",
        "coverage" => "▦",
        "build" => "⚡",
        "visual" => "◉",
        "deploy" => "▲",
        _ => "·",
    }
}

fn format_elapsed(total_seconds: u16) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}

fn status_color(status: &str) -> Color32 {
    match status {
        "done" => CYAN,
        "running" => VIOLET,
        "queued" => GHOST,
        _ => MUTED,
    }
}

fn workspace_status_color(status: &str) -> Color32 {
    match status {
        "synced" | "done" => LIME,
        "active" | "in_progress" | "open" | "current" => CYAN,
        "review" | "approved" | "merged" => BLUE,
        "awaitingApproval" => GOLD,
        "draft" | "queued" => VIOLET,
        "blocked" | "stale" => ROSE,
        "ahead" => ORANGE,
        "closed" => DIM,
        _ => MUTED,
    }
}

fn agent_connection_label(state: &AgentConnectionState) -> &'static str {
    match state {
        AgentConnectionState::Checking => "checking",
        AgentConnectionState::Starting => "starting",
        AgentConnectionState::Ready => "ready",
        AgentConnectionState::Error(_) => "error",
    }
}

fn agent_connection_color(state: &AgentConnectionState) -> Color32 {
    match state {
        AgentConnectionState::Checking => ORANGE,
        AgentConnectionState::Starting => BLUE,
        AgentConnectionState::Ready => LIME,
        AgentConnectionState::Error(_) => ROSE,
    }
}

fn agent_session_status_label(status: AgentSessionStatus) -> &'static str {
    match status {
        AgentSessionStatus::Queued => "queued",
        AgentSessionStatus::Ready => "ready",
        AgentSessionStatus::AwaitingApproval => "awaitingApproval",
        AgentSessionStatus::Running => "running",
        AgentSessionStatus::WaitingInput => "waitingInput",
        AgentSessionStatus::Completed => "completed",
        AgentSessionStatus::Failed => "failed",
        AgentSessionStatus::Cancelled => "cancelled",
    }
}

fn lsp_server_label(server: &LspServerInfo) -> &'static str {
    match server.status {
        dashboard_contracts::LspServerStatus::Ready => "ready",
        dashboard_contracts::LspServerStatus::Unavailable => "unavailable",
    }
}

fn lsp_analysis_label(analysis: &LspDocumentAnalysis) -> &'static str {
    match analysis.status {
        LspAnalysisStatus::Ready => "lsp ready",
        LspAnalysisStatus::Unsupported => "lsp unsupported",
        LspAnalysisStatus::Unavailable => "lsp unavailable",
        LspAnalysisStatus::Failed => "lsp failed",
    }
}

fn lsp_analysis_color(status: LspAnalysisStatus) -> Color32 {
    match status {
        LspAnalysisStatus::Ready => CYAN,
        LspAnalysisStatus::Unsupported => MUTED,
        LspAnalysisStatus::Unavailable => ORANGE,
        LspAnalysisStatus::Failed => ROSE,
    }
}

fn diagnostic_counts(diagnostics: &[LspDiagnostic]) -> (usize, usize, usize, usize) {
    diagnostics.iter().fold((0, 0, 0, 0), |counts, diagnostic| {
        match diagnostic.severity {
            LspDiagnosticSeverity::Error => (counts.0 + 1, counts.1, counts.2, counts.3),
            LspDiagnosticSeverity::Warning => (counts.0, counts.1 + 1, counts.2, counts.3),
            LspDiagnosticSeverity::Information => (counts.0, counts.1, counts.2 + 1, counts.3),
            LspDiagnosticSeverity::Hint => (counts.0, counts.1, counts.2, counts.3 + 1),
        }
    })
}

fn diagnostic_severity_label(severity: LspDiagnosticSeverity) -> &'static str {
    match severity {
        LspDiagnosticSeverity::Error => "error",
        LspDiagnosticSeverity::Warning => "warn",
        LspDiagnosticSeverity::Information => "info",
        LspDiagnosticSeverity::Hint => "hint",
    }
}

fn diagnostic_severity_color(severity: LspDiagnosticSeverity) -> Color32 {
    match severity {
        LspDiagnosticSeverity::Error => ROSE,
        LspDiagnosticSeverity::Warning => ORANGE,
        LspDiagnosticSeverity::Information => BLUE,
        LspDiagnosticSeverity::Hint => MUTED,
    }
}

fn show_document_symbol(
    ui: &mut Ui,
    symbol: &LspDocumentSymbol,
    depth: usize,
    remaining: &mut usize,
) {
    if *remaining == 0 {
        return;
    }

    *remaining -= 1;
    ui.horizontal(|ui| {
        ui.add_space((depth as f32) * 12.0);
        ui.label(
            RichText::new(format!(
                "{} {} · L{}",
                symbol.kind, symbol.name, symbol.line
            ))
            .monospace()
            .color(SOFT),
        );
        if let Some(detail) = &symbol.detail {
            ui.label(RichText::new(detail).monospace().color(DIM));
        }
    });

    for child in &symbol.children {
        if *remaining == 0 {
            break;
        }
        show_document_symbol(ui, child, depth + 1, remaining);
    }
}

fn show_hover_section(ui: &mut Ui, hover: &[LspHoverContent]) {
    ui.label(RichText::new("Hover").strong().color(SOFT));
    ui.add_space(6.0);
    if hover.is_empty() {
        ui.label(
            RichText::new("No hover content returned for the focused line.")
                .monospace()
                .color(DIM),
        );
        return;
    }

    for item in hover.iter().take(3) {
        panel_card(ui, ELEVATED, Some(BORDER), |ui| {
            if let Some(kind) = &item.kind {
                ui.label(RichText::new(kind).monospace().color(BLUE));
                ui.add_space(4.0);
            }
            ui.label(RichText::new(item.value.trim()).monospace().color(SOFT));
        });
    }
}

fn show_location_section(
    ui: &mut Ui,
    title: &str,
    root: &str,
    locations: &[LspLocation],
    limit: usize,
) {
    ui.label(RichText::new(title).strong().color(SOFT));
    ui.add_space(6.0);
    if locations.is_empty() {
        ui.label(
            RichText::new(format!("No {title} returned for the focused line."))
                .monospace()
                .color(DIM),
        );
        return;
    }

    for location in locations.iter().take(limit) {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("L{}:{}", location.line, location.column))
                    .monospace()
                    .color(CYAN),
            );
            ui.label(
                RichText::new(display_location_path(root, &location.path))
                    .monospace()
                    .color(SOFT),
            );
        });
    }

    if locations.len() > limit {
        ui.label(
            RichText::new(format!("{} more locations hidden", locations.len() - limit))
                .monospace()
                .color(DIM),
        );
    }
}

fn display_location_path(root: &str, path: &str) -> String {
    Path::new(path)
        .strip_prefix(root)
        .ok()
        .map(|relative| relative.display().to_string())
        .unwrap_or_else(|| path.to_string())
}

fn default_focus_line(detail: &DetailPanelState) -> Option<u32> {
    if detail.debug_session.active && detail.debug_session.paused_line > 0 {
        return Some(detail.debug_session.paused_line as u32);
    }

    detail
        .code_lines
        .iter()
        .find(|line| line.num > 0)
        .map(|line| line.num as u32)
}

fn max_focus_line(detail: &DetailPanelState) -> Option<u32> {
    detail
        .code_lines
        .iter()
        .filter(|line| line.num > 0)
        .map(|line| line.num as u32)
        .max()
}

fn priority_color(priority: &str) -> Color32 {
    match priority {
        "P0" => ROSE,
        "P1" => ORANGE,
        "P2" => GOLD,
        _ => MUTED,
    }
}

fn agent_color(agent: &str) -> Color32 {
    match agent {
        "Architect" => GOLD,
        "Frontend" => CYAN,
        "Backend" => VIOLET,
        "Stylist" => PINK,
        "Tester" => LIME,
        "DevOps" => BLUE,
        "Repo" => GOLD,
        "Git" => ORANGE,
        "Tree" => CYAN,
        "Hub" => BLUE,
        "Diff" => CYAN,
        "Checks" => LIME,
        "Review" => GOLD,
        "Coverage" => ORANGE,
        "Release" => VIOLET,
        _ => MUTED,
    }
}

fn tint(color: Color32, alpha: f32) -> Color32 {
    let alpha = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn parse_hex(value: &str) -> Option<Color32> {
    let value = value.trim().trim_start_matches('#');
    if value.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&value[0..2], 16).ok()?;
    let g = u8::from_str_radix(&value[2..4], 16).ok()?;
    let b = u8::from_str_radix(&value[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

fn parse_cli_command(raw: &str) -> Option<Vec<String>> {
    let command = raw
        .split_whitespace()
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.to_owned())
        .collect::<Vec<_>>();
    (!command.is_empty()).then_some(command)
}

fn summarize_agent_prompt(prompt: &str) -> String {
    let first_line = prompt.lines().next().unwrap_or("Agent session").trim();
    let mut summary = first_line.chars().take(48).collect::<String>();
    if first_line.chars().count() > 48 {
        summary.push('…');
    }
    if summary.is_empty() {
        "Agent session".into()
    } else {
        summary
    }
}

fn same_workspace_path(left: &str, right: &str) -> bool {
    let left_path = Path::new(left);
    let right_path = Path::new(right);

    if let (Ok(left), Ok(right)) = (left_path.canonicalize(), right_path.canonicalize()) {
        left == right
    } else {
        left_path == right_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dashboard_runtime::create_dashboard_state;

    #[test]
    fn default_focus_line_prefers_paused_line_when_debugger_is_active() {
        let mut detail = create_dashboard_state().detail;
        detail.debug_session.active = true;
        detail.debug_session.paused_line = 14;

        assert_eq!(default_focus_line(&detail), Some(14));
    }

    #[test]
    fn display_location_path_strips_workspace_root_prefix() {
        let location = display_location_path("/tmp/demo", "/tmp/demo/apps/desktop/src/app.rs");
        assert_eq!(location, "apps/desktop/src/app.rs");
    }
}
