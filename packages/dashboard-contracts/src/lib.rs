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
