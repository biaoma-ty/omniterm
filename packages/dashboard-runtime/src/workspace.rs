use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use dashboard_contracts::{
    CodeLine, CoverageAnalysisItem, CoverageSummary, DashboardConnection, DashboardState,
    DashboardTask, DashboardTest, DebugSession, DetailPanelState, PipelineStep, PipelineSummary,
    PipelineTotals, ReviewItem, TaskGitInfo, TaskLiveMetric, TaskTestSnapshot, TestCodeLine,
    WorkspaceBranch, WorkspaceCommit, WorkspaceIssue, WorkspaceMilestone, WorkspaceOpsState,
    WorkspacePullRequest, WorkspaceRepository,
};
use serde::Deserialize;
use serde_json::Value;

use crate::refresh_derived_state;

const CHECK_GIT_DIFF: &str = "git diff --check HEAD";
const CHECK_TYPECHECK: &str = "pnpm typecheck";
const CHECK_RUST_TESTS: &str = "cargo test --workspace";

pub fn hydrate_dashboard_state(state: &mut DashboardState) {
    let preserved_checks = preserve_check_suite(&state.detail);
    let show_changed_paths = state.detail.generated_tests_visible;

    let Ok(snapshot) = collect_workspace_snapshot(&state.detail.workspace) else {
        apply_fallback_workspace_state(state, "git unavailable");
        return;
    };

    let checks = preserved_checks.unwrap_or_else(|| {
        let run_number = 1;
        collect_local_check_suite(&snapshot.root, &snapshot.workspace, run_number)
    });

    apply_live_snapshot(state, &snapshot, checks, show_changed_paths);
}

pub fn run_local_checks(state: &DashboardState) -> DashboardState {
    let mut next = state.clone();
    let show_changed_paths = state.detail.generated_tests_visible;
    let previous_run = preserve_check_suite(&state.detail)
        .map(|suite| suite.pipeline.run_number)
        .unwrap_or(0);

    let Ok(snapshot) = collect_workspace_snapshot(&state.detail.workspace) else {
        hydrate_dashboard_state(&mut next);
        refresh_derived_state(&mut next);
        return next;
    };

    let checks = collect_local_check_suite(
        &snapshot.root,
        &snapshot.workspace,
        previous_run.saturating_add(1),
    );
    apply_live_snapshot(&mut next, &snapshot, checks, show_changed_paths);
    refresh_derived_state(&mut next);
    next
}

#[derive(Debug, Clone)]
struct WorkspaceSnapshot {
    root: PathBuf,
    status: GitStatusSummary,
    workspace: WorkspaceOpsState,
}

#[derive(Debug, Clone, Default)]
struct GitStatusSummary {
    branch_head: String,
    ahead: u16,
    behind: u16,
    dirty_files: u16,
    staged_files: u16,
    changed_paths: Vec<String>,
    untracked_paths: Vec<String>,
}

#[derive(Debug, Clone)]
struct StoredCheckSuite {
    tests: Vec<DashboardTest>,
    coverage: CoverageSummary,
    pipeline: PipelineSummary,
}

#[derive(Debug, Clone)]
struct DiffFileStat {
    path: String,
    added: u16,
    removed: u16,
}

#[derive(Debug, Clone, Default)]
struct DiffSummary {
    added_lines: u16,
    removed_lines: u16,
    code_file: String,
    code_lines: Vec<CodeLine>,
    changed_paths: Vec<String>,
    changed_files: u16,
}

#[derive(Debug, Default)]
struct DiffAnnotations {
    added_lines: BTreeSet<u16>,
    highlight_lines: BTreeSet<u16>,
    anchors: Vec<u16>,
}

#[derive(Debug)]
struct CommandOutcome {
    success: bool,
    stdout: String,
    stderr: String,
    duration: String,
}

fn apply_live_snapshot(
    state: &mut DashboardState,
    snapshot: &WorkspaceSnapshot,
    checks: StoredCheckSuite,
    show_changed_paths: bool,
) {
    let diff = collect_diff_summary(&snapshot.root, &snapshot.status);
    let detail = build_live_detail(snapshot, &diff, checks, show_changed_paths);

    state.product_name = snapshot.workspace.repository.name.to_ascii_uppercase();
    state.badge_label = if snapshot.workspace.github_connected {
        "LIVE WORKSPACE".into()
    } else {
        "LIVE GIT".into()
    };
    state.spend_label = snapshot.workspace.repository.current_branch.clone();
    state.environment_label = if snapshot.workspace.repository.dirty_files
        + snapshot.workspace.repository.staged_files
        > 0
    {
        "worktree dirty".into()
    } else {
        "worktree clean".into()
    };
    state.model_label = if snapshot.workspace.github_connected {
        "git + gh".into()
    } else {
        "git only".into()
    };
    state.selected_task_id = "cards".into();
    state.tasks = build_live_tasks(snapshot, &detail, &diff);
    state.connections = build_live_connections(snapshot, &detail, &diff);
    state.detail = detail;
}

fn apply_fallback_workspace_state(state: &mut DashboardState, reason: &str) {
    state.badge_label = "SEED FALLBACK".into();
    state.model_label = "git unavailable".into();
    state.environment_label = "mock".into();
    state.spend_label = reason.into();
    state.detail.workspace.git_connected = false;
    state.detail.workspace.github_connected = false;
    state.detail.workspace.source_label = format!("seed fallback · {reason}");
}

fn preserve_check_suite(detail: &DetailPanelState) -> Option<StoredCheckSuite> {
    if detail.tests.is_empty() {
        return None;
    }

    let is_live_suite = detail.tests.iter().all(|test| {
        matches!(
            test.name.as_str(),
            CHECK_GIT_DIFF | CHECK_TYPECHECK | CHECK_RUST_TESTS
        )
    });

    if is_live_suite {
        Some(StoredCheckSuite {
            tests: detail.tests.clone(),
            coverage: detail.coverage.clone(),
            pipeline: detail.pipeline.clone(),
        })
    } else {
        None
    }
}

fn collect_workspace_snapshot(seed: &WorkspaceOpsState) -> Result<WorkspaceSnapshot, String> {
    let root = git_root(seed).ok_or_else(|| "git unavailable".to_string())?;
    let status = git_status(&root)?;
    let workspace = collect_workspace_state(seed, &root, &status);

    Ok(WorkspaceSnapshot {
        root,
        status,
        workspace,
    })
}

fn collect_workspace_state(
    seed: &WorkspaceOpsState,
    root: &Path,
    status: &GitStatusSummary,
) -> WorkspaceOpsState {
    let remote_url = run_command(root, "git", &["remote", "get-url", "origin"]).ok();
    let normalized_remote = remote_url
        .as_deref()
        .map(normalize_remote)
        .unwrap_or_else(|| "no remote".into());
    let version = read_workspace_version(root).unwrap_or_else(|| "unknown".into());
    let next_version = latest_tag(root).unwrap_or_else(|| "unreleased".into());
    let recent_commits = git_log(root).unwrap_or_default();
    let last_sync = recent_commits
        .first()
        .map(|commit| commit.relative_time.clone())
        .unwrap_or_else(|| "unknown".into());

    let (issues, issue_ok) = gh_issue_list(root);
    let (pull_requests, pr_ok) = gh_pr_list(root);
    let github_connected = issue_ok && pr_ok;

    let branches = git_branch_list(root, &pull_requests).unwrap_or_default();
    let milestones = derive_milestones(status, issues.len(), &pull_requests);

    let mut fallback = seed.clone();
    fallback.repository = WorkspaceRepository {
        name: repo_name(root, remote_url.as_deref()),
        root: root.display().to_string(),
        remote: normalized_remote,
        current_branch: status.branch_head.clone(),
        version,
        next_version,
        dirty_files: status.dirty_files,
        staged_files: status.staged_files,
        ahead: status.ahead,
        behind: status.behind,
        last_sync,
    };
    fallback.branches = branches;
    fallback.issues = issues;
    fallback.pull_requests = pull_requests;
    fallback.milestones = milestones;
    fallback.recent_commits = recent_commits;
    fallback.git_connected = true;
    fallback.github_connected = github_connected;
    fallback.source_label = if github_connected {
        "live · git + gh".into()
    } else {
        "live · git only".into()
    };
    fallback
}

fn build_live_detail(
    snapshot: &WorkspaceSnapshot,
    diff: &DiffSummary,
    checks: StoredCheckSuite,
    show_changed_paths: bool,
) -> DetailPanelState {
    DetailPanelState {
        title: format!("{} Working Tree", snapshot.workspace.repository.name),
        branch: snapshot.workspace.repository.current_branch.clone(),
        added_lines: diff.added_lines,
        removed_lines: diff.removed_lines,
        code_file: diff.code_file.clone(),
        code_coverage: if checks.coverage.files.is_empty() {
            0
        } else {
            checks.coverage.lines
        },
        tests: checks.tests,
        generated_tests: diff.changed_paths.clone(),
        generated_tests_visible: show_changed_paths,
        code_lines: diff.code_lines.clone(),
        debug_session: DebugSession {
            active: false,
            source_file: diff.code_file.clone(),
            paused_line: 0,
            frames: Vec::new(),
            scopes: Vec::new(),
            console_lines: Vec::new(),
        },
        coverage: checks.coverage,
        reviewer: if snapshot.workspace.github_connected {
            "GitHub".into()
        } else {
            "GitHub unavailable".into()
        },
        reviews: build_review_items(&snapshot.workspace),
        pipeline: checks.pipeline,
        workspace: snapshot.workspace.clone(),
    }
}

fn build_live_tasks(
    snapshot: &WorkspaceSnapshot,
    detail: &DetailPanelState,
    diff: &DiffSummary,
) -> Vec<DashboardTask> {
    let repo = &snapshot.workspace.repository;
    let review_items = build_review_items(&snapshot.workspace);
    let latest_commit = snapshot.workspace.recent_commits.first();
    let check_pass = detail
        .tests
        .iter()
        .filter(|test| test.status == "pass")
        .count() as u16;
    let check_fail = detail
        .tests
        .iter()
        .filter(|test| test.status == "fail")
        .count() as u16;
    let check_total = detail.tests.len() as u16;
    let blocked_issues = snapshot
        .workspace
        .issues
        .iter()
        .filter(|issue| issue.status == "blocked")
        .count() as u16;
    let ready_prs = snapshot
        .workspace
        .pull_requests
        .iter()
        .filter(|pr| matches!(pr.status.as_str(), "review" | "approved"))
        .count() as u16;
    let check_snapshot = if check_total > 0 {
        Some(TaskTestSnapshot {
            pass: check_pass,
            fail: check_fail,
            cov: if detail.coverage.files.is_empty() {
                0
            } else {
                detail.coverage.lines
            },
        })
    } else {
        None
    };

    vec![
        DashboardTask {
            id: "analyze".into(),
            x: 30,
            y: 110,
            w: Some(220),
            nh: Some(110),
            title: "Repository".into(),
            desc: format!("{} · {}", repo.remote, repo.version),
            status: "done".into(),
            agent: "Repo".into(),
            progress: Some(100),
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: Some(true),
                review: None,
            }),
            ts: None,
            live: Some(vec![
                live_metric(
                    "Root",
                    repo.root.rsplit('/').next().unwrap_or("workspace"),
                    "#00f0d0",
                ),
                live_metric("Remote", &repo.remote, "#58a8f8"),
            ]),
        },
        DashboardTask {
            id: "scaffold".into(),
            x: 290,
            y: 95,
            w: Some(220),
            nh: Some(122),
            title: "Current Branch".into(),
            desc: format!("ahead {} · behind {}", repo.ahead, repo.behind),
            status: if repo.ahead == 0 && repo.behind == 0 {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Git".into(),
            progress: Some(branch_progress(repo)),
            target_progress: Some(100),
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: Some(ready_prs > 0),
            }),
            ts: None,
            live: Some(vec![
                live_metric("Ahead", &repo.ahead.to_string(), "#00f0d0"),
                live_metric("Behind", &repo.behind.to_string(), "#f09840"),
            ]),
        },
        DashboardTask {
            id: "sidebar".into(),
            x: 550,
            y: 10,
            w: Some(220),
            nh: Some(148),
            title: "Working Tree".into(),
            desc: format!("{} dirty · {} staged", repo.dirty_files, repo.staged_files),
            status: if repo.dirty_files + repo.staged_files == 0 {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Tree".into(),
            progress: Some(working_tree_progress(repo)),
            target_progress: Some(100),
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: Some(vec![
                live_metric("Files", &diff.changed_files.to_string(), "#00f0d0"),
                live_metric(
                    "Delta",
                    &format!("+{} / -{}", diff.added_lines, diff.removed_lines),
                    "#8e78ff",
                ),
            ]),
        },
        DashboardTask {
            id: "layout".into(),
            x: 550,
            y: 175,
            w: Some(220),
            nh: Some(132),
            title: "Issues".into(),
            desc: if snapshot.workspace.github_connected {
                if snapshot.workspace.issues.is_empty() {
                    "No open issues".into()
                } else {
                    format!("{} open issue(s)", snapshot.workspace.issues.len())
                }
            } else {
                "gh issue list unavailable".into()
            },
            status: if !snapshot.workspace.github_connected {
                "queued".into()
            } else if snapshot.workspace.issues.is_empty() {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Hub".into(),
            progress: Some(if snapshot.workspace.issues.is_empty() {
                100
            } else {
                100u16.saturating_sub(
                    (snapshot.workspace.issues.len() as u16)
                        .saturating_mul(15)
                        .min(85),
                )
            }),
            target_progress: Some(100),
            git: None,
            ts: None,
            live: Some(vec![
                live_metric(
                    "Open",
                    &snapshot.workspace.issues.len().to_string(),
                    "#58a8f8",
                ),
                live_metric("Blocked", &blocked_issues.to_string(), "#f0607a"),
            ]),
        },
        DashboardTask {
            id: "api".into(),
            x: 550,
            y: 325,
            w: Some(220),
            nh: Some(132),
            title: "Pull Requests".into(),
            desc: if snapshot.workspace.github_connected {
                if snapshot.workspace.pull_requests.is_empty() {
                    "No open pull requests".into()
                } else {
                    format!("{} open PR(s)", snapshot.workspace.pull_requests.len())
                }
            } else {
                "gh pr list unavailable".into()
            },
            status: if !snapshot.workspace.github_connected {
                "queued".into()
            } else if snapshot.workspace.pull_requests.is_empty() {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Hub".into(),
            progress: Some(if snapshot.workspace.pull_requests.is_empty() {
                100
            } else {
                snapshot
                    .workspace
                    .milestones
                    .iter()
                    .find(|milestone| milestone.name == "PR checks")
                    .map(|milestone| milestone.progress)
                    .unwrap_or(40)
            }),
            target_progress: Some(100),
            git: None,
            ts: None,
            live: Some(vec![
                live_metric("Ready", &ready_prs.to_string(), "#58a8f8"),
                live_metric(
                    "Open",
                    &snapshot.workspace.pull_requests.len().to_string(),
                    "#8e78ff",
                ),
            ]),
        },
        DashboardTask {
            id: "cards".into(),
            x: 810,
            y: 30,
            w: Some(240),
            nh: Some(195),
            title: "Changed Files".into(),
            desc: if diff.code_file == "No modified file" {
                "Working tree is clean".into()
            } else {
                diff.code_file.clone()
            },
            status: if diff.changed_files == 0 {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Diff".into(),
            progress: Some(working_tree_progress(repo)),
            target_progress: Some(100),
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: Some(!review_items.is_empty()),
            }),
            ts: check_snapshot.clone(),
            live: Some(vec![
                live_metric("Files", &diff.changed_files.to_string(), "#00f0d0"),
                live_metric(
                    "Lines",
                    &format!("+{} / -{}", diff.added_lines, diff.removed_lines),
                    "#8e78ff",
                ),
            ]),
        },
        DashboardTask {
            id: "charts".into(),
            x: 810,
            y: 245,
            w: Some(240),
            nh: Some(176),
            title: "Local Checks".into(),
            desc: if check_total == 0 {
                "No local checks detected".into()
            } else if check_fail > 0 {
                format!("{check_fail} failing / {check_total} total")
            } else {
                format!("{check_pass} passing / {check_total} total")
            },
            status: if check_total == 0 {
                "queued".into()
            } else if check_fail > 0 {
                "running".into()
            } else {
                "done".into()
            },
            agent: "Checks".into(),
            progress: Some(if check_total == 0 {
                0
            } else {
                ((check_pass as u32 * 100) / check_total as u32) as u16
            }),
            target_progress: Some(100),
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: None,
            }),
            ts: check_snapshot,
            live: Some(vec![
                live_metric(
                    "Run",
                    &format!("#{}", detail.pipeline.run_number),
                    "#00f0d0",
                ),
                live_metric("Fail", &check_fail.to_string(), "#f0607a"),
            ]),
        },
        DashboardTask {
            id: "table".into(),
            x: 810,
            y: 440,
            w: Some(240),
            nh: Some(155),
            title: "Recent Commits".into(),
            desc: latest_commit
                .map(|commit| commit.summary.clone())
                .unwrap_or_else(|| "No recent commits".into()),
            status: "done".into(),
            agent: "Git".into(),
            progress: Some(100),
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: Some(vec![
                live_metric(
                    "Recent",
                    &snapshot.workspace.recent_commits.len().to_string(),
                    "#00f0d0",
                ),
                live_metric("Last", &repo.last_sync, "#8e78ff"),
            ]),
        },
        DashboardTask {
            id: "polish".into(),
            x: 1090,
            y: 190,
            w: Some(220),
            nh: Some(108),
            title: "Review Queue".into(),
            desc: if !snapshot.workspace.github_connected {
                "GitHub review data unavailable".into()
            } else if review_items.is_empty() {
                "No active review items".into()
            } else {
                format!("{} review item(s)", review_items.len())
            },
            status: if !snapshot.workspace.github_connected {
                "queued".into()
            } else if review_items.is_empty() {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Review".into(),
            progress: Some(if review_items.is_empty() { 100 } else { 45 }),
            target_progress: Some(100),
            git: None,
            ts: None,
            live: Some(vec![
                live_metric(
                    "PRs",
                    &snapshot.workspace.pull_requests.len().to_string(),
                    "#58a8f8",
                ),
                live_metric("Issues", &review_items.len().to_string(), "#f0607a"),
            ]),
        },
        DashboardTask {
            id: "test".into(),
            x: 1090,
            y: 322,
            w: Some(220),
            nh: Some(108),
            title: "Coverage".into(),
            desc: coverage_description(&detail.coverage),
            status: if detail.coverage.files.is_empty() {
                "queued".into()
            } else if detail.coverage.lines >= 80 {
                "done".into()
            } else {
                "running".into()
            },
            agent: "Coverage".into(),
            progress: Some(if detail.coverage.files.is_empty() {
                0
            } else {
                detail.coverage.lines
            }),
            target_progress: Some(100),
            git: None,
            ts: None,
            live: Some({
                let coverage_value = if detail.coverage.files.is_empty() {
                    "n/a".to_string()
                } else {
                    format!("{}%", detail.coverage.lines)
                };
                vec![
                    live_metric("Lines", &coverage_value, "#f09840"),
                    live_metric("Files", &detail.coverage.files.len().to_string(), "#8e78ff"),
                ]
            }),
        },
        DashboardTask {
            id: "deploy".into(),
            x: 1350,
            y: 255,
            w: Some(220),
            nh: Some(108),
            title: "Release".into(),
            desc: format!("{} → {}", repo.version, repo.next_version),
            status: if repo.dirty_files + repo.staged_files + repo.behind == 0 {
                "done".into()
            } else {
                "queued".into()
            },
            agent: "Release".into(),
            progress: Some(if repo.dirty_files + repo.staged_files + repo.behind == 0 {
                100
            } else {
                40
            }),
            target_progress: Some(100),
            git: Some(TaskGitInfo {
                branch: repo.current_branch.clone(),
                merged: None,
                review: Some(ready_prs > 0),
            }),
            ts: None,
            live: Some(vec![
                live_metric("Ahead", &repo.ahead.to_string(), "#00f0d0"),
                live_metric("Behind", &repo.behind.to_string(), "#f09840"),
            ]),
        },
    ]
}

fn build_live_connections(
    snapshot: &WorkspaceSnapshot,
    detail: &DetailPanelState,
    diff: &DiffSummary,
) -> Vec<DashboardConnection> {
    let worktree_active = diff.changed_files > 0;
    let github_live = snapshot.workspace.github_connected;
    let review_active = !detail.reviews.is_empty();
    let checks_failed = detail.tests.iter().any(|test| test.status == "fail");

    vec![
        connection("analyze", "scaffold", "done"),
        connection(
            "scaffold",
            "sidebar",
            if worktree_active { "active" } else { "done" },
        ),
        connection(
            "scaffold",
            "layout",
            if github_live { "done" } else { "pending" },
        ),
        connection(
            "scaffold",
            "api",
            if github_live { "done" } else { "pending" },
        ),
        connection(
            "sidebar",
            "cards",
            if worktree_active { "active" } else { "done" },
        ),
        connection(
            "sidebar",
            "charts",
            if checks_failed || worktree_active {
                "active"
            } else {
                "done"
            },
        ),
        connection(
            "api",
            "polish",
            if review_active { "active" } else { "pending" },
        ),
        connection("cards", "table", "done"),
        connection(
            "charts",
            "test",
            if detail.coverage.files.is_empty() {
                "pending"
            } else {
                "done"
            },
        ),
        connection(
            "table",
            "deploy",
            if snapshot.workspace.repository.dirty_files == 0 {
                "done"
            } else {
                "active"
            },
        ),
    ]
}

fn build_review_items(workspace: &WorkspaceOpsState) -> Vec<ReviewItem> {
    workspace
        .pull_requests
        .iter()
        .map(|pr| {
            let unresolved_checks = pr.checks_total.saturating_sub(pr.checks_passed);
            let resolved = pr.status == "approved" && unresolved_checks == 0;
            ReviewItem {
                id: format!("review-{}", pr.id.replace(' ', "-").to_ascii_lowercase()),
                file: if pr.branch.is_empty() {
                    "github".into()
                } else {
                    pr.branch.clone()
                },
                line: 0,
                severity: if unresolved_checks > 0 {
                    "critical".into()
                } else if pr.status == "draft" {
                    "suggestion".into()
                } else {
                    "info".into()
                },
                comment: match pr.status.as_str() {
                    "draft" => format!("{} is still draft and not yet ready for review.", pr.id),
                    "approved" => format!(
                        "{} is approved. Reviewers: {}.",
                        pr.id,
                        join_or(&pr.reviewers, "none assigned")
                    ),
                    _ => format!(
                        "{} is awaiting review. Checks: {}/{}.",
                        pr.id, pr.checks_passed, pr.checks_total
                    ),
                },
                fix: if unresolved_checks > 0 {
                    format!(
                        "Re-run local checks and push updates for {} before requesting review.",
                        pr.branch
                    )
                } else if pr.reviewers.is_empty() {
                    "Assign reviewers in GitHub or via gh pr edit --add-reviewer.".into()
                } else {
                    format!("Reviewers: {}", pr.reviewers.join(", "))
                },
                resolved: Some(resolved),
            }
        })
        .collect()
}

fn collect_diff_summary(root: &Path, status: &GitStatusSummary) -> DiffSummary {
    let stats = git_diff_numstat(root).unwrap_or_default();
    let changed_files = stats.len() as u16;
    let added_lines = stats.iter().map(|entry| entry.added).sum::<u16>();
    let removed_lines = stats.iter().map(|entry| entry.removed).sum::<u16>();

    let primary_path = stats
        .iter()
        .max_by_key(|entry| (entry.added as u32) + (entry.removed as u32))
        .map(|entry| entry.path.clone())
        .or_else(|| status.untracked_paths.first().cloned())
        .or_else(|| status.changed_paths.first().cloned());

    let code_file = primary_path
        .clone()
        .unwrap_or_else(|| "No modified file".into());
    let code_lines = primary_path
        .as_deref()
        .map(|path| build_code_preview(root, path))
        .unwrap_or_default();

    let mut changed_paths = stats
        .iter()
        .map(|entry| format!("{} (+{} / -{})", entry.path, entry.added, entry.removed))
        .collect::<Vec<_>>();
    for path in &status.untracked_paths {
        push_unique(&mut changed_paths, format!("{path} (untracked)"));
    }

    DiffSummary {
        added_lines,
        removed_lines,
        code_file,
        code_lines,
        changed_paths,
        changed_files: changed_files.max(status.changed_paths.len() as u16),
    }
}

fn build_code_preview(root: &Path, path: &str) -> Vec<CodeLine> {
    let full_path = root.join(path);
    let Ok(contents) = fs::read_to_string(full_path) else {
        return Vec::new();
    };

    let annotations = git_file_annotations(root, path).unwrap_or_default();
    let lines = contents.lines().collect::<Vec<_>>();
    let total_lines = lines.len() as u16;
    if total_lines == 0 {
        return Vec::new();
    }

    let ranges = visible_ranges(&annotations.anchors, total_lines);
    let mut code_lines = Vec::new();

    for (range_index, (start, end)) in ranges.iter().enumerate() {
        if range_index > 0 {
            code_lines.push(CodeLine {
                num: 0,
                code: "…".into(),
                covered: None,
                added: None,
                removed: None,
                highlight: None,
            });
        }

        for line_number in *start..=*end {
            let code = lines
                .get(line_number.saturating_sub(1) as usize)
                .copied()
                .unwrap_or_default()
                .to_string();
            code_lines.push(CodeLine {
                num: line_number,
                code,
                covered: None,
                added: Some(annotations.added_lines.contains(&line_number)),
                removed: None,
                highlight: Some(annotations.highlight_lines.contains(&line_number)),
            });
        }
    }

    code_lines
}

fn visible_ranges(anchors: &[u16], total_lines: u16) -> Vec<(u16, u16)> {
    if anchors.is_empty() {
        return vec![(1, total_lines.min(80))];
    }

    let mut ranges = anchors
        .iter()
        .map(|anchor| {
            let start = anchor.saturating_sub(3).max(1);
            let end = anchor.saturating_add(6).min(total_lines);
            (start, end)
        })
        .collect::<Vec<_>>();
    ranges.sort_unstable_by_key(|(start, _)| *start);

    let mut merged: Vec<(u16, u16)> = Vec::new();
    for (start, end) in ranges {
        if let Some((_, last_end)) = merged.last_mut() {
            if start <= last_end.saturating_add(2) {
                *last_end = (*last_end).max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    let mut limited = Vec::new();
    let mut remaining = 120u16;
    for (start, end) in merged {
        if remaining == 0 {
            break;
        }
        let len = end.saturating_sub(start).saturating_add(1);
        if len <= remaining {
            limited.push((start, end));
            remaining = remaining.saturating_sub(len);
        } else {
            limited.push((start, start.saturating_add(remaining).saturating_sub(1)));
            break;
        }
    }

    limited
}

fn git_file_annotations(root: &Path, path: &str) -> Result<DiffAnnotations, String> {
    let output = run_git_diff(root, &["--unified=0", "--", path])?;
    let mut annotations = DiffAnnotations::default();
    let mut current_new_line = None::<u16>;

    for line in output.lines() {
        if let Some(header) = line.strip_prefix("@@ ") {
            if let Some((new_start, new_count)) = parse_hunk_header(header) {
                annotations.anchors.push(new_start.max(1));
                if new_count == 0 {
                    annotations.highlight_lines.insert(new_start.max(1));
                } else {
                    for offset in 0..new_count {
                        annotations
                            .highlight_lines
                            .insert(new_start.saturating_add(offset));
                    }
                }
                current_new_line = Some(new_start);
            }
            continue;
        }

        if line.starts_with("+++ ") || line.starts_with("--- ") {
            continue;
        }

        if let Some(new_line) = current_new_line {
            if line.starts_with('+') {
                annotations.added_lines.insert(new_line);
                annotations.highlight_lines.insert(new_line);
                current_new_line = Some(new_line.saturating_add(1));
            } else if line.starts_with(' ') {
                current_new_line = Some(new_line.saturating_add(1));
            }
        }
    }

    Ok(annotations)
}

fn parse_hunk_header(header: &str) -> Option<(u16, u16)> {
    let (_, right) = header.split_once('+')?;
    let (range, _) = right.split_once(" @@").unwrap_or((right, ""));
    let (start, count) = range
        .split_once(',')
        .map(|(start, count)| (start, count))
        .unwrap_or((range, "1"));

    Some((
        start.trim().parse().ok()?,
        count.trim().parse().unwrap_or(1),
    ))
}

fn collect_local_check_suite(
    root: &Path,
    workspace: &WorkspaceOpsState,
    run_number: u16,
) -> StoredCheckSuite {
    let mut tests = Vec::new();
    let mut next_id = 0u16;

    tests.push(run_command_check(
        root,
        next_id,
        CHECK_GIT_DIFF,
        "working tree",
        "git",
        &["diff", "--check", "HEAD"],
        Some("Diff is clean: no whitespace errors or conflict markers."),
    ));
    next_id = next_id.saturating_add(1);

    if has_package_script(root, "typecheck") {
        tests.push(run_command_check(
            root,
            next_id,
            CHECK_TYPECHECK,
            "package.json",
            "pnpm",
            &["typecheck"],
            Some("Workspace type checks completed successfully."),
        ));
        next_id = next_id.saturating_add(1);
    }

    if root.join("Cargo.toml").is_file() {
        tests.push(run_command_check(
            root,
            next_id,
            CHECK_RUST_TESTS,
            "Cargo.toml",
            "cargo",
            &["test", "--workspace"],
            Some("Rust workspace tests completed without failures."),
        ));
    }

    let coverage = build_coverage_summary(root);
    let passed = tests.iter().filter(|test| test.status == "pass").count() as u16;
    let failed = tests.iter().filter(|test| test.status == "fail").count() as u16;
    let coverage_value = if coverage.files.is_empty() {
        0
    } else {
        coverage.lines
    };

    let mut steps = tests
        .iter()
        .map(|test| PipelineStep {
            name: test.name.clone(),
            status: test.status.clone(),
            time: test.duration.clone().unwrap_or_else(|| "—".into()),
            icon: pipeline_icon_for_check(&test.name).into(),
            detail: test.ai_analysis.clone(),
        })
        .collect::<Vec<_>>();

    steps.push(PipelineStep {
        name: "Coverage".into(),
        status: if coverage.files.is_empty() {
            "warn".into()
        } else {
            "pass".into()
        },
        time: "—".into(),
        icon: "coverage".into(),
        detail: Some(coverage_description(&coverage)),
    });
    steps.push(PipelineStep {
        name: "GitHub".into(),
        status: if workspace.github_connected {
            "pass".into()
        } else {
            "warn".into()
        },
        time: "live".into(),
        icon: "gh".into(),
        detail: Some(if workspace.github_connected {
            format!(
                "{} issue(s) · {} PR(s)",
                workspace.issues.len(),
                workspace.pull_requests.len()
            )
        } else {
            "gh unavailable or unauthenticated".into()
        }),
    });

    StoredCheckSuite {
        tests,
        coverage,
        pipeline: PipelineSummary {
            run_number,
            steps,
            totals: PipelineTotals {
                total: passed.saturating_add(failed),
                passed,
                failed,
                coverage: coverage_value,
            },
            deploy_url: workspace.repository.remote.clone(),
            deploy_age: if workspace.pull_requests.is_empty() {
                "no preview configured".into()
            } else {
                format!("{} open PR(s)", workspace.pull_requests.len())
            },
        },
    }
}

fn run_command_check(
    root: &Path,
    id: u16,
    name: &str,
    file: &str,
    program: &str,
    args: &[&str],
    success_summary: Option<&str>,
) -> DashboardTest {
    match run_command_capture(root, program, args) {
        Ok(outcome) => {
            let output = combine_output(&outcome.stdout, &outcome.stderr);
            let preview = build_command_preview(name, &output);
            let summary = if outcome.success {
                success_summary
                    .map(ToOwned::to_owned)
                    .or_else(|| first_non_empty_line(&output))
                    .unwrap_or_else(|| "Command completed successfully.".into())
            } else {
                first_non_empty_line(&outcome.stderr)
                    .or_else(|| first_non_empty_line(&outcome.stdout))
                    .unwrap_or_else(|| "Command failed.".into())
            };

            DashboardTest {
                id,
                name: name.into(),
                status: if outcome.success {
                    "pass".into()
                } else {
                    "fail".into()
                },
                duration: Some(outcome.duration),
                file: file.into(),
                code: preview,
                error: if outcome.success {
                    None
                } else {
                    Some(truncate_output(&output, 2400))
                },
                ai_analysis: Some(summary),
                fix: None,
                asserts: if outcome.success {
                    success_summary.map(|message| vec![message.into()])
                } else {
                    None
                },
            }
        }
        Err(error) => DashboardTest {
            id,
            name: name.into(),
            status: "fail".into(),
            duration: Some("0ms".into()),
            file: file.into(),
            code: Some(vec![test_line(
                1,
                &format!("$ {}", command_string(program, args)),
                None,
            )]),
            error: Some(error.clone()),
            ai_analysis: Some(error),
            fix: None,
            asserts: None,
        },
    }
}

fn build_coverage_summary(root: &Path) -> CoverageSummary {
    let note = if let Some(command) = detect_coverage_command(root) {
        format!("Coverage command detected ({command}) but it has not been run in this session.")
    } else {
        "No coverage command is configured in this repository.".into()
    };

    CoverageSummary {
        statements: 0,
        branches: 0,
        functions: 0,
        lines: 0,
        files: Vec::new(),
        analysis: vec![CoverageAnalysisItem {
            line: "n/a".into(),
            desc: note,
            priority: "info".into(),
        }],
    }
}

fn detect_coverage_command(root: &Path) -> Option<String> {
    let package_json = root.join("package.json");
    let contents = fs::read_to_string(package_json).ok()?;
    let value: Value = serde_json::from_str(&contents).ok()?;
    let scripts = value.get("scripts")?.as_object()?;

    ["coverage", "test:coverage", "coverage:ci"]
        .iter()
        .find(|name| scripts.contains_key(**name))
        .map(|name| format!("pnpm {name}"))
}

fn pipeline_icon_for_check(name: &str) -> &'static str {
    match name {
        CHECK_GIT_DIFF => "git",
        CHECK_TYPECHECK => "ts",
        CHECK_RUST_TESTS => "test",
        _ => "task",
    }
}

fn coverage_description(coverage: &CoverageSummary) -> String {
    if coverage.files.is_empty() {
        coverage
            .analysis
            .first()
            .map(|item| item.desc.clone())
            .unwrap_or_else(|| "Coverage unavailable".into())
    } else {
        format!("{}% lines covered", coverage.lines)
    }
}

fn build_command_preview(command: &str, output: &str) -> Option<Vec<TestCodeLine>> {
    let mut lines = vec![test_line(1, &format!("$ {command}"), None)];

    for (index, line) in output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .take(6)
        .enumerate()
    {
        lines.push(test_line((index + 2) as u16, line, None));
    }

    Some(lines)
}

fn combine_output(stdout: &str, stderr: &str) -> String {
    match (stdout.trim(), stderr.trim()) {
        ("", "") => String::new(),
        ("", stderr) => stderr.to_string(),
        (stdout, "") => stdout.to_string(),
        (stdout, stderr) => format!("{stdout}\n{stderr}"),
    }
}

fn truncate_output(output: &str, max_chars: usize) -> String {
    if output.chars().count() <= max_chars {
        output.to_string()
    } else {
        let truncated = output.chars().take(max_chars).collect::<String>();
        format!("{truncated}\n…")
    }
}

fn first_non_empty_line(output: &str) -> Option<String> {
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

fn command_string(program: &str, args: &[&str]) -> String {
    if args.is_empty() {
        program.into()
    } else {
        format!("{program} {}", args.join(" "))
    }
}

fn test_line(n: u16, t: &str, hl: Option<bool>) -> TestCodeLine {
    TestCodeLine { n, t: t.into(), hl }
}

fn live_metric(label: &str, value: &str, color: &str) -> TaskLiveMetric {
    TaskLiveMetric {
        label: label.into(),
        value: value.into(),
        color: color.into(),
        spark: None,
    }
}

fn connection(from: &str, to: &str, state: &str) -> DashboardConnection {
    DashboardConnection {
        from: from.into(),
        to: to.into(),
        state: state.into(),
    }
}

fn branch_progress(repo: &WorkspaceRepository) -> u16 {
    if repo.ahead == 0 && repo.behind == 0 {
        100
    } else {
        100u16.saturating_sub((repo.ahead + repo.behind).saturating_mul(10).min(70))
    }
}

fn working_tree_progress(repo: &WorkspaceRepository) -> u16 {
    if repo.dirty_files + repo.staged_files == 0 {
        100
    } else {
        100u16.saturating_sub(((repo.dirty_files + repo.staged_files).saturating_mul(12)).min(80))
    }
}

fn join_or(values: &[String], fallback: &str) -> String {
    if values.is_empty() {
        fallback.into()
    } else {
        values.join(", ")
    }
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values.iter().any(|entry| entry == &value) {
        values.push(value);
    }
}

fn git_root(seed: &WorkspaceOpsState) -> Option<PathBuf> {
    let cwd = if seed.repository.root.trim().is_empty() {
        env::current_dir().ok()?
    } else {
        PathBuf::from(seed.repository.root.trim())
    };
    let output = run_command(&cwd, "git", &["rev-parse", "--show-toplevel"]).ok()?;
    Some(PathBuf::from(output))
}

fn git_status(root: &Path) -> Result<GitStatusSummary, String> {
    let output = run_command(root, "git", &["status", "--porcelain=2", "--branch"])?;
    let mut summary = GitStatusSummary::default();

    for line in output.lines() {
        if let Some(head) = line.strip_prefix("# branch.head ") {
            summary.branch_head = head.trim().to_string();
            continue;
        }
        if let Some(rest) = line.strip_prefix("# branch.ab +") {
            let (ahead, behind) = rest.split_once(" -").unwrap_or((rest, "0"));
            summary.ahead = ahead.trim().parse().unwrap_or(0);
            summary.behind = behind.trim().parse().unwrap_or(0);
            continue;
        }

        if let Some(path) = line.strip_prefix("? ") {
            let path = path.trim().to_string();
            summary.dirty_files = summary.dirty_files.saturating_add(1);
            push_unique(&mut summary.changed_paths, path.clone());
            push_unique(&mut summary.untracked_paths, path);
            continue;
        }

        let mut parts = line.split_whitespace();
        let kind = parts.next().unwrap_or_default();
        if !matches!(kind, "1" | "2" | "u") {
            continue;
        }

        let xy = parts.next().unwrap_or("..");
        let mut chars = xy.chars();
        let x = chars.next().unwrap_or('.');
        let y = chars.next().unwrap_or('.');

        if x != '.' {
            summary.staged_files = summary.staged_files.saturating_add(1);
        }
        if y != '.' {
            summary.dirty_files = summary.dirty_files.saturating_add(1);
        }

        if let Some(path) = line.split_whitespace().last() {
            push_unique(&mut summary.changed_paths, path.to_string());
        }
    }

    if summary.branch_head.is_empty() {
        summary.branch_head = "detached".into();
    }

    Ok(summary)
}

fn git_branch_list(
    root: &Path,
    prs: &[WorkspacePullRequest],
) -> Result<Vec<WorkspaceBranch>, String> {
    let output = run_command(root, "git", &["branch", "-vv", "--no-color"])?;
    let mut branches = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            continue;
        }

        let current = trimmed.starts_with('*');
        let body = trimmed
            .strip_prefix('*')
            .or_else(|| trimmed.strip_prefix(' '))
            .unwrap_or(trimmed)
            .trim_start();

        let name = nth_token(body, 0).unwrap_or_default();
        if name.is_empty() {
            continue;
        }

        let after_sha = after_n_tokens(body, 2).unwrap_or_default().trim_start();
        let (upstream, ahead, behind, tip) = if after_sha.starts_with('[') {
            if let Some(close) = after_sha.find(']') {
                let tracking = &after_sha[1..close];
                let tip = after_sha[close + 1..].trim().to_string();
                let (upstream, ahead, behind) = parse_tracking(tracking);
                (upstream, ahead, behind, tip)
            } else {
                (None, 0, 0, after_sha.to_string())
            }
        } else {
            (None, 0, 0, after_sha.to_string())
        };

        let pr_status = prs
            .iter()
            .find(|pr| pr.branch == name)
            .map(|pr| pr.status.as_str());

        branches.push(WorkspaceBranch {
            name: name.to_string(),
            status: derive_branch_status(current, ahead, behind, pr_status),
            tip,
            upstream,
            ahead,
            behind,
            current,
        });
    }

    Ok(branches)
}

fn nth_token(input: &str, index: usize) -> Option<&str> {
    input.split_whitespace().nth(index)
}

fn after_n_tokens(input: &str, count: usize) -> Option<&str> {
    let mut consumed = 0usize;
    let mut in_token = false;

    for (index, ch) in input.char_indices() {
        if ch.is_whitespace() {
            if in_token {
                consumed += 1;
                in_token = false;
                if consumed == count {
                    return Some(&input[index..]);
                }
            }
        } else {
            in_token = true;
        }
    }

    if in_token {
        consumed += 1;
    }

    if consumed == count {
        Some("")
    } else {
        None
    }
}

fn parse_tracking(input: &str) -> (Option<String>, u16, u16) {
    let (upstream, details) = input
        .split_once(':')
        .map(|(left, right)| (Some(left.trim().to_string()), right.trim()))
        .unwrap_or_else(|| (Some(input.trim().to_string()), ""));

    let mut ahead = 0;
    let mut behind = 0;
    for part in details.split(',') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("ahead ") {
            ahead = value.trim().parse().unwrap_or(0);
        } else if let Some(value) = part.strip_prefix("behind ") {
            behind = value.trim().parse().unwrap_or(0);
        }
    }

    let upstream = upstream.and_then(|value| {
        if value.eq_ignore_ascii_case("gone") {
            None
        } else {
            Some(value)
        }
    });

    (upstream, ahead, behind)
}

fn derive_branch_status(current: bool, ahead: u16, behind: u16, pr_status: Option<&str>) -> String {
    if current {
        "current".into()
    } else if let Some(status) = pr_status {
        status.into()
    } else if behind > 0 {
        "stale".into()
    } else if ahead > 0 {
        "ahead".into()
    } else {
        "synced".into()
    }
}

fn git_log(root: &Path) -> Result<Vec<WorkspaceCommit>, String> {
    let output = run_command(
        root,
        "git",
        &[
            "log",
            "--pretty=format:%H%x1f%h%x1f%an%x1f%ar%x1f%s",
            "-n",
            "8",
        ],
    )?;

    Ok(output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\u{1f}');
            Some(WorkspaceCommit {
                sha: parts.next()?.to_string(),
                short_sha: parts.next()?.to_string(),
                author: parts.next()?.to_string(),
                relative_time: parts.next()?.to_string(),
                summary: parts.next()?.to_string(),
            })
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct GhUser {
    login: String,
}

#[derive(Debug, Deserialize)]
struct GhLabel {
    name: String,
}

#[derive(Debug, Deserialize)]
struct GhIssueItem {
    number: u64,
    title: String,
    state: String,
    labels: Vec<GhLabel>,
    assignees: Vec<GhUser>,
}

fn gh_issue_list(root: &Path) -> (Vec<WorkspaceIssue>, bool) {
    let output = match run_command(
        root,
        "gh",
        &[
            "issue",
            "list",
            "--limit",
            "20",
            "--json",
            "number,title,state,labels,assignees",
        ],
    ) {
        Ok(output) => output,
        Err(_) => return (Vec::new(), false),
    };

    let parsed: Vec<GhIssueItem> = serde_json::from_str(&output).unwrap_or_default();
    let issues = parsed
        .into_iter()
        .map(|issue| {
            let labels = issue
                .labels
                .into_iter()
                .map(|label| label.name)
                .collect::<Vec<_>>();
            WorkspaceIssue {
                id: format!("#{}", issue.number),
                title: issue.title,
                status: derive_issue_status(&issue.state, &labels),
                priority: derive_priority(&labels),
                assignees: issue.assignees.into_iter().map(|user| user.login).collect(),
                labels,
            }
        })
        .collect();

    (issues, true)
}

#[derive(Debug, Deserialize)]
struct GhPrItem {
    number: u64,
    title: String,
    state: String,
    #[serde(rename = "isDraft")]
    is_draft: bool,
    #[serde(rename = "headRefName")]
    head_ref_name: String,
    #[serde(rename = "reviewDecision")]
    review_decision: Option<String>,
    #[serde(rename = "statusCheckRollup", default)]
    status_check_rollup: Vec<Value>,
    #[serde(rename = "updatedAt")]
    updated_at: String,
    #[serde(default)]
    assignees: Vec<GhUser>,
    #[serde(rename = "reviewRequests", default)]
    review_requests: Vec<GhUser>,
}

fn gh_pr_list(root: &Path) -> (Vec<WorkspacePullRequest>, bool) {
    let output = match run_command(
        root,
        "gh",
        &[
            "pr",
            "list",
            "--limit",
            "20",
            "--json",
            "number,title,state,isDraft,headRefName,reviewDecision,statusCheckRollup,updatedAt,assignees,reviewRequests",
        ],
    ) {
        Ok(output) => output,
        Err(_) => return (Vec::new(), false),
    };

    let parsed: Vec<GhPrItem> = serde_json::from_str(&output).unwrap_or_default();
    let prs = parsed
        .into_iter()
        .map(|pr| {
            let (checks_passed, checks_total) = summarize_checks(&pr.status_check_rollup);
            let reviewers = if pr.review_requests.is_empty() {
                pr.assignees
                    .into_iter()
                    .map(|user| user.login)
                    .collect::<Vec<_>>()
            } else {
                pr.review_requests
                    .into_iter()
                    .map(|user| user.login)
                    .collect::<Vec<_>>()
            };

            WorkspacePullRequest {
                id: format!("PR #{}", pr.number),
                title: pr.title,
                status: derive_pr_status(&pr.state, pr.is_draft, pr.review_decision.as_deref()),
                branch: pr.head_ref_name,
                reviewers,
                checks_passed,
                checks_total,
                updated_at: shorten_timestamp(&pr.updated_at),
            }
        })
        .collect();

    (prs, true)
}

fn derive_issue_status(state: &str, labels: &[String]) -> String {
    let lowered = labels
        .iter()
        .map(|label| label.to_ascii_lowercase())
        .collect::<Vec<_>>();

    if lowered
        .iter()
        .any(|label| matches!(label.as_str(), "blocked" | "blocker"))
    {
        "blocked".into()
    } else if lowered.iter().any(|label| {
        matches!(
            label.as_str(),
            "in progress" | "in-progress" | "in_progress" | "doing"
        )
    }) {
        "in_progress".into()
    } else if lowered
        .iter()
        .any(|label| matches!(label.as_str(), "review" | "needs-review"))
    {
        "review".into()
    } else if state.eq_ignore_ascii_case("closed") {
        "closed".into()
    } else {
        "open".into()
    }
}

fn derive_priority(labels: &[String]) -> String {
    for label in labels {
        let normalized = label.to_ascii_uppercase();
        if matches!(normalized.as_str(), "P0" | "P1" | "P2" | "P3") {
            return normalized;
        }
    }
    "P2".into()
}

fn derive_pr_status(state: &str, is_draft: bool, review_decision: Option<&str>) -> String {
    if state.eq_ignore_ascii_case("merged") {
        "merged".into()
    } else if is_draft {
        "draft".into()
    } else if matches!(review_decision, Some("APPROVED")) {
        "approved".into()
    } else if state.eq_ignore_ascii_case("open") {
        "review".into()
    } else {
        state.to_ascii_lowercase()
    }
}

fn summarize_checks(entries: &[Value]) -> (u16, u16) {
    let total = entries.len() as u16;
    let passed = entries
        .iter()
        .filter(|entry| {
            entry
                .get("conclusion")
                .and_then(Value::as_str)
                .map(|value| matches!(value, "SUCCESS" | "NEUTRAL" | "SKIPPED"))
                .or_else(|| {
                    entry.get("status").and_then(Value::as_str).map(|value| {
                        value.eq_ignore_ascii_case("completed")
                            && entry.get("conclusion").and_then(Value::as_str).is_none()
                    })
                })
                .unwrap_or(false)
        })
        .count() as u16;

    (passed, total)
}

fn derive_milestones(
    status: &GitStatusSummary,
    issue_count: usize,
    pull_requests: &[WorkspacePullRequest],
) -> Vec<WorkspaceMilestone> {
    let tree_progress = if status.dirty_files == 0 && status.staged_files == 0 {
        100
    } else {
        100u16
            .saturating_sub(((status.dirty_files + status.staged_files).saturating_mul(12)).min(80))
    };
    let pr_progress = if pull_requests.is_empty() {
        100
    } else {
        let passed = pull_requests
            .iter()
            .map(|pr| pr.checks_passed as u32)
            .sum::<u32>();
        let total = pull_requests
            .iter()
            .map(|pr| pr.checks_total as u32)
            .sum::<u32>()
            .max(1);
        ((passed * 100) / total) as u16
    };
    let issue_progress = if issue_count == 0 {
        100
    } else {
        100u16.saturating_sub((issue_count as u16).saturating_mul(15).min(75))
    };

    vec![
        WorkspaceMilestone {
            name: "Working tree".into(),
            status: if tree_progress == 100 {
                "done".into()
            } else {
                "active".into()
            },
            progress: tree_progress,
            eta: if tree_progress == 100 {
                "clean".into()
            } else {
                "pending commit".into()
            },
        },
        WorkspaceMilestone {
            name: "Branch sync".into(),
            status: if status.behind == 0 {
                "synced".into()
            } else {
                "stale".into()
            },
            progress: if status.behind == 0 { 100 } else { 35 },
            eta: if status.behind == 0 {
                "up to date".into()
            } else {
                format!("behind {}", status.behind)
            },
        },
        WorkspaceMilestone {
            name: "Issue backlog".into(),
            status: if issue_count == 0 {
                "done".into()
            } else {
                "active".into()
            },
            progress: issue_progress,
            eta: if issue_count == 0 {
                "clear".into()
            } else {
                format!("{issue_count} open")
            },
        },
        WorkspaceMilestone {
            name: "PR checks".into(),
            status: if pull_requests.is_empty() {
                "done".into()
            } else if pr_progress == 100 {
                "approved".into()
            } else {
                "review".into()
            },
            progress: pr_progress,
            eta: if pull_requests.is_empty() {
                "no open PR".into()
            } else {
                format!("{} open", pull_requests.len())
            },
        },
    ]
}

fn read_workspace_version(root: &Path) -> Option<String> {
    let package_json = root.join("package.json");
    if package_json.is_file() {
        let contents = fs::read_to_string(package_json).ok()?;
        let value: Value = serde_json::from_str(&contents).ok()?;
        if let Some(version) = value.get("version").and_then(Value::as_str) {
            return Some(version.to_string());
        }
    }

    let cargo_toml = root.join("Cargo.toml");
    let contents = fs::read_to_string(cargo_toml).ok()?;
    for line in contents.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("version = ") {
            return Some(rest.trim_matches('"').to_string());
        }
    }
    None
}

fn latest_tag(root: &Path) -> Option<String> {
    run_command(root, "git", &["describe", "--tags", "--abbrev=0"]).ok()
}

fn repo_name(root: &Path, remote: Option<&str>) -> String {
    if let Some(remote) = remote {
        let normalized = normalize_remote(remote);
        if let Some(name) = normalized.split('/').next_back() {
            return name.to_string();
        }
    }

    root.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("workspace")
        .to_string()
}

fn normalize_remote(remote: &str) -> String {
    let remote = remote.trim().trim_end_matches(".git");
    if let Some(rest) = remote.strip_prefix("https://") {
        return rest.to_string();
    }
    if let Some(rest) = remote.strip_prefix("http://") {
        return rest.to_string();
    }
    if let Some(rest) = remote.strip_prefix("git@") {
        return rest.replace(':', "/");
    }
    remote.to_string()
}

fn shorten_timestamp(value: &str) -> String {
    value.split('T').next().unwrap_or(value).to_string()
}

fn has_package_script(root: &Path, script_name: &str) -> bool {
    let package_json = root.join("package.json");
    let Ok(contents) = fs::read_to_string(package_json) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&contents) else {
        return false;
    };

    value
        .get("scripts")
        .and_then(Value::as_object)
        .map(|scripts| scripts.contains_key(script_name))
        .unwrap_or(false)
}

fn git_diff_numstat(root: &Path) -> Result<Vec<DiffFileStat>, String> {
    let output = run_git_diff(root, &["--numstat", "--relative"])?;

    Ok(output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let added = parts.next()?;
            let removed = parts.next()?;
            let path = parts.next()?.to_string();

            Some(DiffFileStat {
                path,
                added: added.parse().unwrap_or(0),
                removed: removed.parse().unwrap_or(0),
            })
        })
        .collect())
}

fn run_git_diff(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut head_args = vec!["diff"];
    head_args.extend_from_slice(args);
    head_args.push("HEAD");

    run_command(root, "git", &head_args).or_else(|_| {
        let mut plain_args = vec!["diff"];
        plain_args.extend_from_slice(args);
        run_command(root, "git", &plain_args)
    })
}

fn run_command(root: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| error.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

fn run_command_capture(
    root: &Path,
    program: &str,
    args: &[&str],
) -> Result<CommandOutcome, String> {
    let started = Instant::now();
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| error.to_string())?;

    Ok(CommandOutcome {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        duration: format_duration(started.elapsed().as_millis()),
    })
}

fn format_duration(elapsed_ms: u128) -> String {
    if elapsed_ms < 1000 {
        format!("{elapsed_ms}ms")
    } else {
        format!("{:.1}s", elapsed_ms as f64 / 1000.0)
    }
}
