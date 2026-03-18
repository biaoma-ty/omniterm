use std::path::Path;

use dashboard_contracts::{
    CodeLine, CoverageAnalysisItem, CoverageFile, CoverageSummary, DashboardConnection,
    DashboardState, DashboardSummary, DashboardTask, DashboardTest, DebugConsoleLine, DebugFrame,
    DebugScope, DebugSession, DebugVariable, DetailPanelState, PipelineStep, PipelineSummary,
    PipelineTotals, ReviewItem, TaskGitInfo, TaskLiveMetric, TaskTestSnapshot, TestCodeLine,
    WorkspaceBranch, WorkspaceCommit, WorkspaceIssue, WorkspaceMilestone, WorkspaceOpsState,
    WorkspacePullRequest, WorkspaceRepository,
};

pub fn create_dashboard_state() -> DashboardState {
    create_dashboard_state_for_workspace(None)
}

pub fn create_dashboard_state_for_workspace(workspace_root: Option<&Path>) -> DashboardState {
    let mut state = DashboardState {
        product_name: "NEXUS".into(),
        badge_label: "TEST + DEBUG".into(),
        spend_label: "$0.42".into(),
        elapsed_seconds: 47,
        environment_label: "Frontend".into(),
        model_label: "Opus".into(),
        summary: DashboardSummary {
            done: 0,
            running: 0,
            passed: 0,
            total: 0,
            failed: 0,
            coverage: 0,
        },
        selected_task_id: "cards".into(),
        tasks: build_tasks(),
        connections: build_connections(),
        detail: build_detail(workspace_root),
    };

    crate::workspace::hydrate_dashboard_state(&mut state);
    refresh_derived_state(&mut state);
    state
}

pub fn refresh_derived_state(state: &mut DashboardState) {
    let done = state
        .tasks
        .iter()
        .filter(|task| task.status == "done")
        .count() as u16;
    let running = state
        .tasks
        .iter()
        .filter(|task| task.status == "running")
        .count() as u16;
    let passed = state
        .detail
        .tests
        .iter()
        .filter(|test| test.status == "pass")
        .count() as u16;
    let failed = state
        .detail
        .tests
        .iter()
        .filter(|test| test.status == "fail")
        .count() as u16;
    let total = state.detail.tests.len() as u16;
    let coverage = if state.detail.coverage.files.is_empty() {
        0
    } else {
        state.detail.coverage.lines
    };

    state.summary = DashboardSummary {
        done,
        running,
        passed,
        total,
        failed,
        coverage,
    };

    state.detail.pipeline.totals = PipelineTotals {
        total,
        passed,
        failed,
        coverage,
    };

    state.detail.code_coverage = coverage;
}

fn build_tasks() -> Vec<DashboardTask> {
    vec![
        DashboardTask {
            id: "analyze".into(),
            x: 30,
            y: 110,
            w: Some(200),
            nh: Some(105),
            title: "Analyze".into(),
            desc: "Parse requirements".into(),
            status: "done".into(),
            agent: "Architect".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "main".into(),
                merged: Some(true),
                review: None,
            }),
            ts: None,
            live: None,
        },
        DashboardTask {
            id: "scaffold".into(),
            x: 270,
            y: 95,
            w: Some(200),
            nh: Some(115),
            title: "Scaffold".into(),
            desc: "Next.js + Tailwind init".into(),
            status: "done".into(),
            agent: "Backend".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/scaffold".into(),
                merged: Some(true),
                review: None,
            }),
            ts: None,
            live: None,
        },
        DashboardTask {
            id: "sidebar".into(),
            x: 510,
            y: 10,
            w: Some(200),
            nh: Some(145),
            title: "Sidebar".into(),
            desc: "Navigation + collapse".into(),
            status: "done".into(),
            agent: "Frontend".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/sidebar".into(),
                merged: Some(true),
                review: None,
            }),
            ts: Some(TaskTestSnapshot {
                pass: 8,
                fail: 0,
                cov: 84,
            }),
            live: None,
        },
        DashboardTask {
            id: "layout".into(),
            x: 510,
            y: 175,
            w: Some(200),
            nh: Some(130),
            title: "Layout".into(),
            desc: "Grid + responsive".into(),
            status: "done".into(),
            agent: "Frontend".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/layout".into(),
                merged: Some(true),
                review: None,
            }),
            ts: Some(TaskTestSnapshot {
                pass: 6,
                fail: 0,
                cov: 78,
            }),
            live: None,
        },
        DashboardTask {
            id: "api".into(),
            x: 510,
            y: 325,
            w: Some(200),
            nh: Some(130),
            title: "API Layer".into(),
            desc: "Typed endpoints + mock data".into(),
            status: "done".into(),
            agent: "Backend".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/api".into(),
                merged: Some(true),
                review: None,
            }),
            ts: Some(TaskTestSnapshot {
                pass: 12,
                fail: 0,
                cov: 91,
            }),
            live: None,
        },
        DashboardTask {
            id: "cards".into(),
            x: 750,
            y: 30,
            w: Some(210),
            nh: Some(195),
            title: "Metric Cards".into(),
            desc: "KPI cards + sparkline".into(),
            status: "running".into(),
            agent: "Frontend".into(),
            progress: Some(72),
            target_progress: Some(78),
            git: Some(TaskGitInfo {
                branch: "feat/metric-cards".into(),
                merged: None,
                review: Some(true),
            }),
            ts: Some(TaskTestSnapshot {
                pass: 5,
                fail: 1,
                cov: 76,
            }),
            live: Some(vec![
                TaskLiveMetric {
                    label: "Lines".into(),
                    value: "89".into(),
                    color: "#00f0d0".into(),
                    spark: Some(vec![12, 25, 38, 45, 56, 62, 71, 78, 84, 89]),
                },
                TaskLiveMetric {
                    label: "Tokens".into(),
                    value: "2.4k".into(),
                    color: "#8e78ff".into(),
                    spark: Some(vec![100, 350, 600, 900, 1200, 1500, 1800, 2000, 2200, 2400]),
                },
            ]),
        },
        DashboardTask {
            id: "charts".into(),
            x: 750,
            y: 245,
            w: Some(210),
            nh: Some(175),
            title: "Charts".into(),
            desc: "Revenue + Users graphs".into(),
            status: "running".into(),
            agent: "Frontend".into(),
            progress: Some(49),
            target_progress: Some(55),
            git: Some(TaskGitInfo {
                branch: "feat/charts".into(),
                merged: None,
                review: None,
            }),
            ts: Some(TaskTestSnapshot {
                pass: 3,
                fail: 0,
                cov: 62,
            }),
            live: Some(vec![TaskLiveMetric {
                label: "Lines".into(),
                value: "67".into(),
                color: "#00f0d0".into(),
                spark: Some(vec![8, 15, 22, 30, 38, 44, 50, 55, 60, 67]),
            }]),
        },
        DashboardTask {
            id: "table".into(),
            x: 750,
            y: 440,
            w: Some(210),
            nh: Some(155),
            title: "Data Table".into(),
            desc: "Transactions + sort/filter".into(),
            status: "running".into(),
            agent: "Frontend".into(),
            progress: Some(26),
            target_progress: Some(32),
            git: Some(TaskGitInfo {
                branch: "feat/table".into(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: Some(vec![TaskLiveMetric {
                label: "Lines".into(),
                value: "41".into(),
                color: "#00f0d0".into(),
                spark: Some(vec![5, 10, 15, 20, 25, 28, 32, 35, 38, 41]),
            }]),
        },
        DashboardTask {
            id: "polish".into(),
            x: 1000,
            y: 200,
            w: Some(200),
            nh: Some(100),
            title: "Polish".into(),
            desc: "Animation + theme".into(),
            status: "queued".into(),
            agent: "Stylist".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/polish".into(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: None,
        },
        DashboardTask {
            id: "test".into(),
            x: 1000,
            y: 320,
            w: Some(200),
            nh: Some(100),
            title: "E2E Test".into(),
            desc: "End-to-end suite".into(),
            status: "queued".into(),
            agent: "Tester".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "feat/e2e".into(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: None,
        },
        DashboardTask {
            id: "deploy".into(),
            x: 1240,
            y: 255,
            w: Some(200),
            nh: Some(100),
            title: "Deploy".into(),
            desc: "Vercel preview".into(),
            status: "queued".into(),
            agent: "DevOps".into(),
            progress: None,
            target_progress: None,
            git: Some(TaskGitInfo {
                branch: "main".into(),
                merged: None,
                review: None,
            }),
            ts: None,
            live: None,
        },
    ]
}

fn build_connections() -> Vec<DashboardConnection> {
    vec![
        connection("analyze", "scaffold", "done"),
        connection("scaffold", "sidebar", "done"),
        connection("scaffold", "layout", "done"),
        connection("scaffold", "api", "done"),
        connection("layout", "cards", "active"),
        connection("api", "cards", "active"),
        connection("layout", "charts", "active"),
        connection("api", "charts", "active"),
        connection("api", "table", "active"),
        connection("cards", "polish", "pending"),
        connection("charts", "polish", "pending"),
        connection("table", "polish", "pending"),
        connection("polish", "test", "pending"),
        connection("test", "deploy", "pending"),
    ]
}

fn connection(from: &str, to: &str, state: &str) -> DashboardConnection {
    DashboardConnection {
        from: from.into(),
        to: to.into(),
        state: state.into(),
    }
}

fn build_detail(workspace_root: Option<&Path>) -> DetailPanelState {
    DetailPanelState {
        title: "Metric Cards".into(),
        branch: "feat/metric-cards".into(),
        added_lines: 89,
        removed_lines: 0,
        code_file: "MetricCard.tsx".into(),
        code_coverage: 76,
        tests: build_tests(),
        generated_tests: vec![
            "trend arrow direction matches sign".into(),
            "number countUp animation on change".into(),
            "aria-label present on metric value".into(),
            "visual snapshot regression test".into(),
        ],
        generated_tests_visible: false,
        code_lines: build_code_lines(),
        debug_session: build_debug_session(),
        coverage: build_coverage(),
        reviewer: "Sonnet".into(),
        reviews: build_reviews(),
        pipeline: build_pipeline(),
        workspace: build_workspace(workspace_root),
    }
}

fn build_tests() -> Vec<DashboardTest> {
    vec![
        DashboardTest {
            id: 0,
            name: "renders card with correct value".into(),
            status: "pass".into(),
            duration: Some("12ms".into()),
            file: "MetricCard.test.tsx".into(),
            code: Some(vec![
                test_line(4, r#"it("renders card with correct value", () => {"#, None),
                test_line(5, "  render(<MetricCard metric={mock} />);", None),
                test_line(6, r#"  expect(screen.getByText("12,847"))"#, None),
                test_line(7, "    .toBeInTheDocument();", None),
                test_line(8, "});", None),
            ]),
            error: None,
            ai_analysis: None,
            fix: None,
            asserts: Some(vec![
                "Renders without crashing".into(),
                "Shows formatted '12,847'".into(),
                "Correct label 'Revenue'".into(),
            ]),
        },
        DashboardTest {
            id: 1,
            name: "negative trend shows red indicator".into(),
            status: "fail".into(),
            duration: Some("8ms".into()),
            file: "MetricCard.test.tsx".into(),
            code: Some(vec![
                test_line(10, r#"it("negative trend shows red", () => {"#, None),
                test_line(11, "  const m = { ...mock, trend: -5.2 };", None),
                test_line(12, "  render(<MetricCard metric={m} />);", None),
                test_line(13, "  const el = screen.getByTestId(", Some(true)),
                test_line(14, r#"    "trend-indicator""#, Some(true)),
                test_line(15, "  );", None),
                test_line(16, r#"  expect(el).toHaveClass("text-red-500");"#, None),
                test_line(17, "});", None),
            ]),
            error: Some(
                "TestingLibraryElementError: Unable to find element\n  by: [data-testid=\"trend-indicator\"]\n\n<body>\n  <div class=\"group relative p-4\">\n    <p class=\"text-xs\">Revenue</p>\n    <span class=\"text-2xl\">12,847</span>\n    <span class=\"text-sm\">-5.2%</span>\n              ↑ missing testid here\n  </div>\n</body>".into(),
            ),
            ai_analysis: Some("The trend indicator span exists but is missing the data-testid attribute. The component renders trend text correctly, but the test cannot locate it. This is a component bug, not a test bug.".into()),
            fix: Some("// MetricCard.tsx line 22:\n// Before:\n<span className={cn(...)}>\n\n// After:\n<span\n  data-testid=\"trend-indicator\"\n  className={cn(...)}\n>".into()),
            asserts: None,
        },
        DashboardTest {
            id: 2,
            name: "sparkline renders data points".into(),
            status: "pass".into(),
            duration: Some("15ms".into()),
            file: "Sparkline.test.tsx".into(),
            code: None,
            error: None,
            ai_analysis: None,
            fix: None,
            asserts: Some(vec![
                "SVG has correct viewBox".into(),
                "Polyline has 10 points".into(),
                "Gradient fill applied".into(),
            ]),
        },
        DashboardTest {
            id: 3,
            name: "handles empty data gracefully".into(),
            status: "pass".into(),
            duration: Some("4ms".into()),
            file: "MetricCard.test.tsx".into(),
            code: None,
            error: None,
            ai_analysis: None,
            fix: None,
            asserts: Some(vec![
                "No crash on empty metric".into(),
                "Fallback '—' displayed".into(),
            ]),
        },
        DashboardTest {
            id: 4,
            name: "hover tooltip shows details".into(),
            status: "pass".into(),
            duration: Some("22ms".into()),
            file: "MetricCard.test.tsx".into(),
            code: None,
            error: None,
            ai_analysis: None,
            fix: None,
            asserts: Some(vec![
                "Tooltip visible on hover".into(),
                "Full number shown".into(),
                "Disappears on leave".into(),
            ]),
        },
        DashboardTest {
            id: 5,
            name: "responsive at mobile breakpoint".into(),
            status: "pass".into(),
            duration: Some("18ms".into()),
            file: "MetricCard.test.tsx".into(),
            code: None,
            error: None,
            ai_analysis: None,
            fix: None,
            asserts: Some(vec![
                "Full width at <640px".into(),
                "Sparkline hidden on mobile".into(),
            ]),
        },
    ]
}

fn test_line(n: u16, t: &str, hl: Option<bool>) -> TestCodeLine {
    TestCodeLine { n, t: t.into(), hl }
}

fn build_code_lines() -> Vec<CodeLine> {
    vec![
        code_line(1, "// MetricCard component", None, None, None, None),
        code_line(
            2,
            "// Renders a single KPI card with sparkline",
            None,
            None,
            None,
            None,
        ),
        code_line(3, "", None, None, None, None),
        code_line(4, "interface MetricCardProps {", None, None, None, None),
        code_line(5, "  metric: Metric;", None, None, None, None),
        code_line(6, "}", None, None, None, None),
        code_line(7, "", None, None, None, None),
        code_line(
            8,
            "export function MetricCard({ metric }: MetricCardProps) {",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            9,
            "  const trend = metric.trend;",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            10,
            "  const isPositive = trend >= 0;",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(11, "", None, None, None, None),
        code_line(12, "  return (", Some(true), Some(true), None, None),
        code_line(
            13,
            "    <div className=\"group relative p-4 rounded-xl\"",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            14,
            "         border bg-card hover:border-primary/50\">",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            15,
            "      <p className=\"text-xs text-muted\">",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            16,
            "        {metric.label}",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(17, "      </p>", Some(true), None, None, None),
        code_line(
            18,
            "      <div className=\"mt-1 flex items-end gap-2\">",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            19,
            "        <span className=\"text-2xl font-semibold\">",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            20,
            "          {formatNumber(metric.value)}",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(21, "        </span>", Some(true), None, None, None),
        code_line(
            22,
            "        <span",
            Some(true),
            Some(true),
            None,
            Some(true),
        ),
        code_line(
            23,
            "          className={cn(\"text-sm\",",
            Some(true),
            None,
            None,
            Some(true),
        ),
        code_line(
            24,
            "            isPositive ? \"text-green\" : \"text-red\"",
            Some(false),
            None,
            None,
            Some(true),
        ),
        code_line(25, "          )}", Some(false), None, None, None),
        code_line(26, "        >", Some(true), None, None, None),
        code_line(
            27,
            "          {isPositive ? \"↑\" : \"↓\"} {Math.abs(trend)}%",
            Some(false),
            None,
            None,
            None,
        ),
        code_line(28, "        </span>", Some(true), None, None, None),
        code_line(29, "      </div>", Some(true), None, None, None),
        code_line(
            30,
            "      <div className=\"mt-3\">",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(
            31,
            "        <Sparkline data={metric.sparkData} />",
            Some(true),
            Some(true),
            None,
            None,
        ),
        code_line(32, "      </div>", Some(true), None, None, None),
        code_line(33, "    </div>", Some(true), None, None, None),
        code_line(34, "  );", Some(true), None, None, None),
        code_line(35, "}", Some(true), None, None, None),
    ]
}

fn code_line(
    num: u16,
    code: &str,
    covered: Option<bool>,
    added: Option<bool>,
    removed: Option<bool>,
    highlight: Option<bool>,
) -> CodeLine {
    CodeLine {
        num,
        code: code.into(),
        covered,
        added,
        removed,
        highlight,
    }
}

fn build_debug_session() -> DebugSession {
    DebugSession {
        active: false,
        source_file: "MetricCard.tsx".into(),
        paused_line: 24,
        frames: vec![
            DebugFrame {
                fn_name: "MetricCard".into(),
                file: "MetricCard.tsx".into(),
                line: 24,
            },
            DebugFrame {
                fn_name: "renderWithHooks".into(),
                file: "react-dom.js".into(),
                line: 1042,
            },
            DebugFrame {
                fn_name: "mountIndeterminate".into(),
                file: "react-dom.js".into(),
                line: 1588,
            },
        ],
        scopes: vec![
            DebugScope {
                name: "Local".into(),
                vars: vec![
                    DebugVariable {
                        name: "metric".into(),
                        value: "{ label: \"Revenue\", value: 12847, trend: -5.2 }".into(),
                        r#type: "Metric".into(),
                        changed: None,
                    },
                    DebugVariable {
                        name: "trend".into(),
                        value: "-5.2".into(),
                        r#type: "number".into(),
                        changed: Some(true),
                    },
                    DebugVariable {
                        name: "isPositive".into(),
                        value: "false".into(),
                        r#type: "boolean".into(),
                        changed: Some(true),
                    },
                ],
            },
            DebugScope {
                name: "Props".into(),
                vars: vec![DebugVariable {
                    name: "metric".into(),
                    value: "Metric { label, value, trend, sparkData }".into(),
                    r#type: "Props".into(),
                    changed: None,
                }],
            },
        ],
        console_lines: vec![
            console_line("input", "metric.trend"),
            console_line("result", "-5.2"),
            console_line("input", "isPositive"),
            console_line("result", "false"),
            console_line("input", "document.querySelector('[data-testid]')"),
            console_line("result", "null  // missing testid attribute"),
            console_line("warn", "No element with data-testid found"),
        ],
    }
}

fn console_line(r#type: &str, text: &str) -> DebugConsoleLine {
    DebugConsoleLine {
        r#type: r#type.into(),
        text: text.into(),
    }
}

fn build_coverage() -> CoverageSummary {
    CoverageSummary {
        statements: 82,
        branches: 68,
        functions: 91,
        lines: 76,
        files: vec![
            CoverageFile {
                name: "MetricCard.tsx".into(),
                cov: 76,
                map: vec![
                    Some(1),
                    Some(1),
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(1),
                    Some(1),
                    Some(1),
                    None,
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(0),
                    Some(0),
                    Some(1),
                    Some(0),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                ],
                uncov: Some("L24-25, L27".into()),
            },
            CoverageFile {
                name: "Sparkline.tsx".into(),
                cov: 88,
                map: vec![
                    Some(1),
                    Some(1),
                    Some(1),
                    None,
                    None,
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(0),
                    Some(0),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                    Some(1),
                ],
                uncov: Some("L13-14 (error boundary)".into()),
            },
        ],
        analysis: vec![
            coverage_analysis("L24", "negative trend className branch", "high"),
            coverage_analysis("L27", "trend arrow direction conditional", "high"),
            coverage_analysis("L13-14", "Sparkline empty data boundary", "medium"),
        ],
    }
}

fn coverage_analysis(line: &str, desc: &str, priority: &str) -> CoverageAnalysisItem {
    CoverageAnalysisItem {
        line: line.into(),
        desc: desc.into(),
        priority: priority.into(),
    }
}

fn build_reviews() -> Vec<ReviewItem> {
    vec![
        ReviewItem {
            id: "trend-testid".into(),
            file: "MetricCard.tsx".into(),
            line: 22,
            severity: "critical".into(),
            comment: "Trend span missing data-testid, causing test failure.".into(),
            fix: "Add data-testid=\"trend-indicator\" to <span>.".into(),
            resolved: None,
        },
        ReviewItem {
            id: "spark-memo".into(),
            file: "Sparkline.tsx".into(),
            line: 8,
            severity: "suggestion".into(),
            comment: "SVG path recalculates every render. Wrap path generation in useMemo.".into(),
            fix: "const pathD = useMemo(() => calcPath(data), [data]);".into(),
            resolved: None,
        },
    ]
}

fn build_pipeline() -> PipelineSummary {
    PipelineSummary {
        run_number: 17,
        steps: vec![
            pipeline_step("Install deps", "pass", "4.2s", "pkg", None),
            pipeline_step("TypeScript", "pass", "2.1s", "ts", None),
            pipeline_step("ESLint", "pass", "1.8s", "lint", None),
            pipeline_step("Unit tests", "warn", "3.4s", "test", Some("5/6 · 1 fail")),
            pipeline_step("Build", "pass", "8.7s", "build", None),
            pipeline_step("Visual snapshot", "running", "—", "visual", None),
            pipeline_step("Deploy preview", "queued", "—", "deploy", None),
        ],
        totals: PipelineTotals {
            total: 6,
            passed: 5,
            failed: 1,
            coverage: 76,
        },
        deploy_url: "saas-dash-feat-cards-a1b2c3.vercel.app".into(),
        deploy_age: "12s ago".into(),
    }
}

fn build_workspace(workspace_root: Option<&Path>) -> WorkspaceOpsState {
    let default_root = workspace_root
        .map(|root| root.display().to_string())
        .unwrap_or_else(|| "~/Develop/Source/Learn/Agents/omniterm".into());
    let default_name = workspace_root
        .and_then(|root| root.file_name())
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("omniterm")
        .to_string();

    WorkspaceOpsState {
        repository: WorkspaceRepository {
            name: default_name,
            root: default_root,
            remote: "github.com/biaoma-ty/omniterm".into(),
            current_branch: "feat/metric-cards".into(),
            version: "0.14.0-alpha.3".into(),
            next_version: "0.14.0-alpha.4".into(),
            dirty_files: 4,
            staged_files: 2,
            ahead: 3,
            behind: 1,
            last_sync: "2m ago".into(),
        },
        branches: vec![
            workspace_branch(
                "main",
                "synced",
                "Embed runtime and add GitHub Actions",
                Some("origin/main"),
                0,
                0,
                false,
            ),
            workspace_branch(
                "feat/metric-cards",
                "active",
                "Metric cards lane in progress",
                Some("origin/feat/metric-cards"),
                3,
                1,
                true,
            ),
            workspace_branch(
                "feat/charts",
                "review",
                "Charts lane awaiting review",
                Some("origin/feat/charts"),
                2,
                0,
                false,
            ),
            workspace_branch(
                "feat/table",
                "blocked",
                "Table lane blocked on fixture updates",
                Some("origin/feat/table"),
                1,
                2,
                false,
            ),
        ],
        issues: vec![
            workspace_issue(
                "#128",
                "Metric trend indicator missing stable selector",
                "in_progress",
                "P1",
                vec!["Codex"],
                vec!["cards", "P1"],
            ),
            workspace_issue(
                "#131",
                "Table lane blocked on stale schema fixture",
                "blocked",
                "P0",
                vec!["Backend"],
                vec!["table", "P0", "blocked"],
            ),
            workspace_issue(
                "#133",
                "Charts lane needs review on tooltip density",
                "review",
                "P2",
                vec!["Design"],
                vec!["charts", "P2", "review"],
            ),
        ],
        pull_requests: vec![
            workspace_pr(
                "PR #42",
                "feat: ship metric cards lane",
                "draft",
                "feat/metric-cards",
                vec!["Sonnet".into(), "Mabiao".into()],
                5,
                6,
                "8m ago",
            ),
            workspace_pr(
                "PR #41",
                "feat: charts workspace lane",
                "review",
                "feat/charts",
                vec!["Mabiao".into()],
                7,
                7,
                "21m ago",
            ),
        ],
        milestones: vec![
            workspace_milestone("Workspace graph", "done", 100, "shipped"),
            workspace_milestone("Metric cards lane", "active", 78, "today"),
            workspace_milestone("Review + merge train", "active", 64, "today"),
            workspace_milestone("Preview release", "queued", 24, "tomorrow"),
        ],
        recent_commits: vec![WorkspaceCommit {
            sha: "seed".into(),
            short_sha: "seed".into(),
            author: "system".into(),
            relative_time: "fallback".into(),
            summary: "Seed workspace data".into(),
        }],
        git_connected: false,
        github_connected: false,
        source_label: "seed fallback".into(),
    }
}

fn pipeline_step(
    name: &str,
    status: &str,
    time: &str,
    icon: &str,
    detail: Option<&str>,
) -> PipelineStep {
    PipelineStep {
        name: name.into(),
        status: status.into(),
        time: time.into(),
        icon: icon.into(),
        detail: detail.map(str::to_owned),
    }
}

fn workspace_branch(
    name: &str,
    status: &str,
    tip: &str,
    upstream: Option<&str>,
    ahead: u16,
    behind: u16,
    current: bool,
) -> WorkspaceBranch {
    WorkspaceBranch {
        name: name.into(),
        status: status.into(),
        tip: tip.into(),
        upstream: upstream.map(str::to_owned),
        ahead,
        behind,
        current,
    }
}

fn workspace_issue(
    id: &str,
    title: &str,
    status: &str,
    priority: &str,
    assignees: Vec<&str>,
    labels: Vec<&str>,
) -> WorkspaceIssue {
    WorkspaceIssue {
        id: id.into(),
        title: title.into(),
        status: status.into(),
        priority: priority.into(),
        assignees: assignees.into_iter().map(str::to_owned).collect(),
        labels: labels.into_iter().map(str::to_owned).collect(),
    }
}

fn workspace_pr(
    id: &str,
    title: &str,
    status: &str,
    branch: &str,
    reviewers: Vec<String>,
    checks_passed: u16,
    checks_total: u16,
    updated_at: &str,
) -> WorkspacePullRequest {
    WorkspacePullRequest {
        id: id.into(),
        title: title.into(),
        status: status.into(),
        branch: branch.into(),
        reviewers,
        checks_passed,
        checks_total,
        updated_at: updated_at.into(),
    }
}

fn workspace_milestone(name: &str, status: &str, progress: u16, eta: &str) -> WorkspaceMilestone {
    WorkspaceMilestone {
        name: name.into(),
        status: status.into(),
        progress,
        eta: eta.into(),
    }
}
