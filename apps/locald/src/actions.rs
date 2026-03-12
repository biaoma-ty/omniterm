use crate::seed::{create_dashboard_state, refresh_derived_state};
use dashboard_contracts::{DashboardState, DashboardTest};

#[derive(Debug, Clone, Copy)]
pub enum DashboardAction {
    GenerateTests,
    StartDebug,
    StopDebug,
    RunAllTests,
    ApplyFix,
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
            "reset" => Some(Self::Reset),
            _ => None,
        }
    }
}

pub fn reduce_dashboard_state(state: &DashboardState, action: DashboardAction) -> DashboardState {
    match action {
        DashboardAction::Reset => create_dashboard_state(),
        DashboardAction::GenerateTests => {
            let mut next = state.clone();
            next.detail.generated_tests_visible = true;
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::StartDebug => {
            let mut next = state.clone();
            next.detail.debug_session.active = true;
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::StopDebug => {
            let mut next = state.clone();
            next.detail.debug_session.active = false;
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::RunAllTests => {
            let mut next = state.clone();
            next.detail.pipeline.run_number += 1;
            let failed = next.detail.tests.iter().any(|test| test.status == "fail");
            for step in &mut next.detail.pipeline.steps {
                if step.name == "Unit tests" {
                    if failed {
                        step.status = "warn".into();
                        step.detail = Some("5/6 · 1 fail".into());
                        step.time = "3.4s".into();
                    } else {
                        step.status = "pass".into();
                        step.detail = Some("6/6 · all green".into());
                        step.time = "2.9s".into();
                    }
                }
            }
            refresh_derived_state(&mut next);
            next
        }
        DashboardAction::ApplyFix => apply_trend_indicator_fix(state),
    }
}

fn apply_trend_indicator_fix(state: &DashboardState) -> DashboardState {
    let mut next = state.clone();

    if let Some(test) = next.detail.tests.iter_mut().find(|test| test.id == 1) {
        *test = DashboardTest {
            status: "pass".into(),
            ai_analysis: Some(
                "Resolved. The span now exposes a stable test id and the selector passes.".into(),
            ),
            asserts: Some(vec![
                "Negative trend uses the red utility class".into(),
                "Selector can target `data-testid=\"trend-indicator\"`".into(),
                "Arrow direction flips for negative values".into(),
            ]),
            error: None,
            fix: None,
            ..test.clone()
        };
    }

    if let Some(task) = next.tasks.iter_mut().find(|task| task.id == "cards") {
        if let Some(snapshot) = &mut task.ts {
            snapshot.pass = 6;
            snapshot.fail = 0;
            snapshot.cov = 84;
        }
        task.progress = Some(78);
    }

    for line in &mut next.detail.code_lines {
        match line.num {
            22 => {
                line.code = "        <span data-testid=\"trend-indicator\"".into();
                line.highlight = Some(false);
            }
            23 | 24 | 25 | 27 => {
                line.covered = Some(true);
                line.highlight = Some(false);
            }
            _ => {}
        }
    }

    next.detail.coverage.statements = 87;
    next.detail.coverage.branches = 82;
    next.detail.coverage.functions = 91;
    next.detail.coverage.lines = 84;
    for file in &mut next.detail.coverage.files {
        if file.name == "MetricCard.tsx" {
            file.cov = 84;
            file.uncov = None;
            if let Some(entry) = file.map.get_mut(23) {
                *entry = Some(1);
            }
            if let Some(entry) = file.map.get_mut(24) {
                *entry = Some(1);
            }
            if let Some(entry) = file.map.get_mut(26) {
                *entry = Some(1);
            }
        }
    }
    next.detail
        .coverage
        .analysis
        .retain(|item| item.line == "L13-14");

    for review in &mut next.detail.reviews {
        if review.id == "trend-testid" {
            review.resolved = Some(true);
        }
    }

    for step in &mut next.detail.pipeline.steps {
        match step.name.as_str() {
            "Unit tests" => {
                step.status = "pass".into();
                step.detail = Some("6/6 · all green".into());
                step.time = "2.9s".into();
            }
            "Visual snapshot" => {
                step.status = "pass".into();
                step.time = "4.1s".into();
            }
            "Deploy preview" => {
                step.status = "running".into();
                step.time = "starting".into();
            }
            _ => {}
        }
    }
    next.detail.pipeline.deploy_age = "just now".into();

    refresh_derived_state(&mut next);
    next
}
