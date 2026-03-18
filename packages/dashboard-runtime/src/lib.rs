use std::env;
use std::path::{Path, PathBuf};

mod actions;
mod seed;
mod workspace;

use dashboard_contracts::DashboardState;

pub use actions::{reduce_dashboard_state, DashboardAction};
pub use seed::{
    create_dashboard_state, create_dashboard_state_for_workspace, refresh_derived_state,
};
pub use workspace::{hydrate_dashboard_state, run_local_checks};

#[derive(Debug, Clone)]
pub struct RuntimeStore {
    dashboard: DashboardState,
    workspace_root: Option<PathBuf>,
}

impl Default for RuntimeStore {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeStore {
    pub fn new() -> Self {
        Self::with_workspace_root(env::current_dir().ok())
    }

    pub fn with_workspace_root(workspace_root: Option<PathBuf>) -> Self {
        let workspace_root = normalize_workspace_root(workspace_root);
        Self {
            dashboard: create_dashboard_state_for_workspace(workspace_root.as_deref()),
            workspace_root,
        }
    }

    pub fn snapshot(&self) -> DashboardState {
        self.dashboard.clone()
    }

    pub fn workspace_root(&self) -> Option<&Path> {
        self.workspace_root.as_deref()
    }

    pub fn set_workspace_root(
        &mut self,
        workspace_root: impl Into<PathBuf>,
    ) -> Result<DashboardState, String> {
        let workspace_root = workspace_root.into();
        if !workspace_root.is_dir() {
            return Err(format!(
                "Workspace path `{}` is not a directory.",
                workspace_root.display()
            ));
        }

        let workspace_root = normalize_workspace_root(Some(workspace_root));
        self.dashboard = create_dashboard_state_for_workspace(workspace_root.as_deref());
        self.workspace_root = workspace_root;
        Ok(self.dashboard.clone())
    }

    pub fn dispatch(&mut self, action: DashboardAction) -> DashboardState {
        let next = reduce_dashboard_state(&self.dashboard, action);
        self.workspace_root = dashboard_workspace_root(&next);
        self.dashboard = next.clone();
        next
    }

    pub fn dispatch_path(&mut self, value: &str) -> Option<DashboardState> {
        let action = DashboardAction::from_path(value)?;
        Some(self.dispatch(action))
    }
}

fn normalize_workspace_root(workspace_root: Option<PathBuf>) -> Option<PathBuf> {
    workspace_root.map(|root| root.canonicalize().unwrap_or(root))
}

fn dashboard_workspace_root(dashboard: &DashboardState) -> Option<PathBuf> {
    let root = dashboard.detail.workspace.repository.root.trim();
    if root.is_empty() {
        None
    } else {
        Some(PathBuf::from(root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn set_workspace_root_updates_dashboard_root() {
        let tempdir = tempdir().expect("tempdir");
        let initial = tempdir.path().join("initial");
        let target = tempdir.path().join("target");
        std::fs::create_dir_all(&initial).expect("initial workspace");
        std::fs::create_dir_all(&target).expect("target workspace");
        let mut runtime = RuntimeStore::with_workspace_root(Some(initial));

        let dashboard = runtime
            .set_workspace_root(&target)
            .expect("set workspace root");
        let canonical_target = target.canonicalize().expect("canonical target");

        assert_eq!(
            dashboard.detail.workspace.repository.root,
            canonical_target.display().to_string()
        );
        assert_eq!(runtime.workspace_root(), Some(canonical_target.as_path()));
    }

    #[test]
    fn reset_preserves_selected_workspace_root() {
        let tempdir = tempdir().expect("tempdir");
        let workspace = tempdir.path().join("workspace");
        std::fs::create_dir_all(&workspace).expect("workspace");
        let mut runtime = RuntimeStore::with_workspace_root(Some(workspace.clone()));

        let dashboard = runtime.dispatch(DashboardAction::Reset);
        let canonical_workspace = workspace.canonicalize().expect("canonical workspace");

        assert_eq!(
            dashboard.detail.workspace.repository.root,
            canonical_workspace.display().to_string()
        );
    }
}
