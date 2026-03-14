mod actions;
mod seed;
mod workspace;

use dashboard_contracts::DashboardState;

pub use actions::{reduce_dashboard_state, DashboardAction};
pub use seed::{create_dashboard_state, refresh_derived_state};
pub use workspace::{hydrate_dashboard_state, run_local_checks};

#[derive(Debug, Clone)]
pub struct RuntimeStore {
    dashboard: DashboardState,
}

impl Default for RuntimeStore {
    fn default() -> Self {
        Self {
            dashboard: create_dashboard_state(),
        }
    }
}

impl RuntimeStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> DashboardState {
        self.dashboard.clone()
    }

    pub fn dispatch(&mut self, action: DashboardAction) -> DashboardState {
        let next = reduce_dashboard_state(&self.dashboard, action);
        self.dashboard = next.clone();
        next
    }

    pub fn dispatch_path(&mut self, value: &str) -> Option<DashboardState> {
        let action = DashboardAction::from_path(value)?;
        Some(self.dispatch(action))
    }
}
