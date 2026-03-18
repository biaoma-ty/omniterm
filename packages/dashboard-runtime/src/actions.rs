use std::path::PathBuf;

use crate::{
    create_dashboard_state_for_workspace, hydrate_dashboard_state, refresh_derived_state,
    run_local_checks,
};
use dashboard_contracts::DashboardState;

#[derive(Debug, Clone, Copy)]
pub enum DashboardAction {
    GenerateTests,
    StartDebug,
    StopDebug,
    RunAllTests,
    ApplyFix,
    SyncWorkspace,
    RequestReview,
    Reset,
}

impl DashboardAction {
    pub fn from_path(value: &str) -> Option<Self> {
        match value {
            "generate-tests" => Some(Self::GenerateTests),
            "start-debug" => Some(Self::StartDebug),
            "stop-debug" => Some(Self::StopDebug),
            "run-all-tests" => Some(Self::RunAllTests),
            "apply-fix" => Some(Self::ApplyFix),
            "sync-workspace" => Some(Self::SyncWorkspace),
            "request-review" => Some(Self::RequestReview),
            "reset" => Some(Self::Reset),
            _ => None,
        }
    }
}

pub fn reduce_dashboard_state(state: &DashboardState, action: DashboardAction) -> DashboardState {
    match action {
        DashboardAction::Reset => {
            create_dashboard_state_for_workspace(active_workspace_root(state).as_deref())
        }
        DashboardAction::GenerateTests => {
            let mut next = state.clone();
            hydrate_dashboard_state(&mut next);
            next.detail.generated_tests_visible = true;
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::StartDebug => {
            let mut next = state.clone();
            hydrate_dashboard_state(&mut next);
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::StopDebug => {
            let mut next = state.clone();
            hydrate_dashboard_state(&mut next);
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::RunAllTests => run_local_checks(state),
        DashboardAction::ApplyFix => sync_workspace(state),
        DashboardAction::SyncWorkspace => sync_workspace(state),
        DashboardAction::RequestReview => request_review(state),
    }
}

fn sync_workspace(state: &DashboardState) -> DashboardState {
    let mut next = state.clone();
    hydrate_dashboard_state(&mut next);
    refresh_derived_state(&mut next);
    next
}

fn request_review(state: &DashboardState) -> DashboardState {
    let mut next = state.clone();
    hydrate_dashboard_state(&mut next);
    refresh_derived_state(&mut next);
    next
}

fn active_workspace_root(state: &DashboardState) -> Option<PathBuf> {
    let root = state.detail.workspace.repository.root.trim();
    if root.is_empty() {
        None
    } else {
        Some(PathBuf::from(root))
    }
}
