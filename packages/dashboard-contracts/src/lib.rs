use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskGitInfo {
    pub branch: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub merged: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub review: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskTestSnapshot {
    pub pass: u16,
    pub fail: u16,
    pub cov: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskLiveMetric {
    pub label: String,
    pub value: String,
    pub color: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub spark: Option<Vec<u16>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTask {
    pub id: String,
    pub x: u16,
    pub y: u16,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub w: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub nh: Option<u16>,
    pub title: String,
    pub desc: String,
    pub status: String,
    pub agent: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub progress: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub target_progress: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub git: Option<TaskGitInfo>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ts: Option<TaskTestSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub live: Option<Vec<TaskLiveMetric>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardConnection {
    pub from: String,
    pub to: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestCodeLine {
    pub n: u16,
    pub t: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub hl: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTest {
    pub id: u16,
    pub name: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub duration: Option<String>,
    pub file: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub code: Option<Vec<TestCodeLine>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ai_analysis: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub fix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub asserts: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLine {
    pub num: u16,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub covered: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub added: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub removed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub highlight: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugFrame {
    #[serde(rename = "fn")]
    pub fn_name: String,
    pub file: String,
    pub line: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugVariable {
    pub name: String,
    pub value: String,
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub changed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugScope {
    pub name: String,
    pub vars: Vec<DebugVariable>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugConsoleLine {
    pub r#type: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugSession {
    pub active: bool,
    pub source_file: String,
    pub paused_line: u16,
    pub frames: Vec<DebugFrame>,
    pub scopes: Vec<DebugScope>,
    pub console_lines: Vec<DebugConsoleLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageFile {
    pub name: String,
    pub cov: u16,
    pub map: Vec<Option<u8>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub uncov: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageAnalysisItem {
    pub line: String,
    pub desc: String,
    pub priority: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageSummary {
    pub statements: u16,
    pub branches: u16,
    pub functions: u16,
    pub lines: u16,
    pub files: Vec<CoverageFile>,
    pub analysis: Vec<CoverageAnalysisItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    pub id: String,
    pub file: String,
    pub line: u16,
    pub severity: String,
    pub comment: String,
    pub fix: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub resolved: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineStep {
    pub name: String,
    pub status: String,
    pub time: String,
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineTotals {
    pub total: u16,
    pub passed: u16,
    pub failed: u16,
    pub coverage: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineSummary {
    pub run_number: u16,
    pub steps: Vec<PipelineStep>,
    pub totals: PipelineTotals,
    pub deploy_url: String,
    pub deploy_age: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceRepository {
    pub name: String,
    pub root: String,
    pub remote: String,
    pub current_branch: String,
    pub version: String,
    pub next_version: String,
    pub dirty_files: u16,
    pub staged_files: u16,
    pub ahead: u16,
    pub behind: u16,
    pub last_sync: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBranch {
    pub name: String,
    pub status: String,
    pub tip: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub upstream: Option<String>,
    pub ahead: u16,
    pub behind: u16,
    pub current: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceIssue {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assignees: Vec<String>,
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePullRequest {
    pub id: String,
    pub title: String,
    pub status: String,
    pub branch: String,
    pub reviewers: Vec<String>,
    pub checks_passed: u16,
    pub checks_total: u16,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceMilestone {
    pub name: String,
    pub status: String,
    pub progress: u16,
    pub eta: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceCommit {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub relative_time: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceOpsState {
    pub repository: WorkspaceRepository,
    pub branches: Vec<WorkspaceBranch>,
    pub issues: Vec<WorkspaceIssue>,
    pub pull_requests: Vec<WorkspacePullRequest>,
    pub milestones: Vec<WorkspaceMilestone>,
    pub recent_commits: Vec<WorkspaceCommit>,
    pub git_connected: bool,
    pub github_connected: bool,
    pub source_label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailPanelState {
    pub title: String,
    pub branch: String,
    pub added_lines: u16,
    pub removed_lines: u16,
    pub code_file: String,
    pub code_coverage: u16,
    pub tests: Vec<DashboardTest>,
    pub generated_tests: Vec<String>,
    pub generated_tests_visible: bool,
    pub code_lines: Vec<CodeLine>,
    pub debug_session: DebugSession,
    pub coverage: CoverageSummary,
    pub reviewer: String,
    pub reviews: Vec<ReviewItem>,
    pub pipeline: PipelineSummary,
    pub workspace: WorkspaceOpsState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub done: u16,
    pub running: u16,
    pub passed: u16,
    pub total: u16,
    pub failed: u16,
    pub coverage: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub product_name: String,
    pub badge_label: String,
    pub spend_label: String,
    pub elapsed_seconds: u16,
    pub environment_label: String,
    pub model_label: String,
    pub summary: DashboardSummary,
    pub selected_task_id: String,
    pub tasks: Vec<DashboardTask>,
    pub connections: Vec<DashboardConnection>,
    pub detail: DetailPanelState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardEnvelope {
    pub state: DashboardState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWorkspaceRequest {
    pub root: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentProviderKind {
    Cli,
    Api,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentTransport {
    Stdio,
    Http,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentApprovalPolicy {
    Auto,
    Manual,
}

impl Default for AgentApprovalPolicy {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentExecutionPolicy {
    #[serde(default)]
    pub approval_policy: AgentApprovalPolicy,
    #[serde(default = "default_true")]
    pub allow_local_cli: bool,
    #[serde(default = "default_true")]
    pub allow_remote_api: bool,
}

impl Default for AgentExecutionPolicy {
    fn default() -> Self {
        Self {
            approval_policy: AgentApprovalPolicy::Auto,
            allow_local_cli: true,
            allow_remote_api: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPendingApproval {
    pub summary: String,
    pub reason: String,
    pub requested_at: String,
    pub input: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentSessionStatus {
    Queued,
    Ready,
    AwaitingApproval,
    Running,
    WaitingInput,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentEventKind {
    Status,
    System,
    ApprovalRequired,
    Input,
    Message,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProvider {
    pub id: String,
    pub label: String,
    pub kind: AgentProviderKind,
    pub transport: AgentTransport,
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub default_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub command: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub auth_env: Option<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionProviderConfig {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub command: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub auth_env: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub id: String,
    pub title: String,
    pub provider_id: String,
    pub provider_kind: AgentProviderKind,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub model: Option<String>,
    pub status: AgentSessionStatus,
    pub created_at: String,
    pub updated_at: String,
    pub prompt: String,
    #[serde(default)]
    pub execution_policy: AgentExecutionPolicy,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pending_approval: Option<AgentPendingApproval>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEvent {
    pub id: u64,
    pub session_id: String,
    pub kind: AgentEventKind,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAgentSessionRequest {
    pub provider_id: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub provider_config: Option<AgentSessionProviderConfig>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub execution_policy: Option<AgentExecutionPolicy>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionInputRequest {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionApprovalRequest {
    pub approved: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProvidersEnvelope {
    pub providers: Vec<AgentProvider>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderTestRequest {
    pub provider_id: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub provider_config: Option<AgentSessionProviderConfig>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderTestResult {
    pub provider_id: String,
    pub ok: bool,
    pub checked_at: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionsEnvelope {
    pub sessions: Vec<AgentSession>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionEnvelope {
    pub session: AgentSession,
    pub events: Vec<AgentEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEventsEnvelope {
    pub session: AgentSession,
    pub events: Vec<AgentEvent>,
    pub next_event_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LspServerStatus {
    Ready,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LspAnalysisStatus {
    Ready,
    Unsupported,
    Unavailable,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LspDiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspServerInfo {
    pub id: String,
    pub label: String,
    pub language: String,
    pub status: LspServerStatus,
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub version: Option<String>,
    #[serde(default)]
    pub command: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDiagnostic {
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub severity: LspDiagnosticSeverity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentSymbol {
    pub name: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
    pub line: u32,
    pub end_line: u32,
    #[serde(default)]
    pub children: Vec<LspDocumentSymbol>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentAnalysis {
    pub status: LspAnalysisStatus,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub server_id: Option<String>,
    pub root: String,
    pub path: String,
    pub language: String,
    pub generated_at: String,
    #[serde(default)]
    pub diagnostics: Vec<LspDiagnostic>,
    #[serde(default)]
    pub symbols: Vec<LspDocumentSymbol>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentAnalysisRequest {
    pub root: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentPositionRequest {
    pub root: String,
    pub path: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspHoverContent {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub kind: Option<String>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspLocation {
    pub path: String,
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentPositionInsight {
    pub status: LspAnalysisStatus,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub server_id: Option<String>,
    pub root: String,
    pub path: String,
    pub line: u32,
    pub column: u32,
    pub generated_at: String,
    #[serde(default)]
    pub hover: Vec<LspHoverContent>,
    #[serde(default)]
    pub definitions: Vec<LspLocation>,
    #[serde(default)]
    pub references: Vec<LspLocation>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspServersEnvelope {
    pub servers: Vec<LspServerInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentAnalysisEnvelope {
    pub analysis: LspDocumentAnalysis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspDocumentPositionEnvelope {
    pub insight: LspDocumentPositionInsight,
}

fn default_true() -> bool {
    true
}
