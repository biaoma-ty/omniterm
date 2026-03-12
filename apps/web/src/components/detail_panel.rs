use dashboard_contracts::{CodeLine, CoverageFile, DashboardTest, DetailPanelState, ReviewItem};
use yew::prelude::*;

use crate::components::primitives::{Badge, Dot, Ring};
use crate::ui::{
    alpha, pipeline_icon, BLUE, CYAN, DIM, GOLD, LIME, MUTED, ORANGE, ROSE, VIOLET,
};

#[derive(Properties, PartialEq)]
pub struct DetailPanelProps {
    pub detail: DetailPanelState,
    pub pending_action: Option<String>,
    pub on_action: Callback<String>,
    pub on_close: Callback<()>,
}

#[function_component(DetailPanel)]
pub fn detail_panel(props: &DetailPanelProps) -> Html {
    let tab = use_state(|| "test".to_string());
    let expanded_test = use_state(|| Some(1u16));
    let breakpoints = use_state(|| vec![8u16, 14u16]);

    {
        let tab = tab.clone();
        let debug_active = props.detail.debug_session.active;
        use_effect_with(debug_active, move |active| {
            if *active {
                tab.set("debug".to_string());
            }
            || ()
        });
    }

    let passing_tests = props
        .detail
        .tests
        .iter()
        .filter(|test| test.status == "pass")
        .count();
    let failed_tests = props
        .detail
        .tests
        .iter()
        .filter(|test| test.status == "fail")
        .count();
    let open_reviews = props
        .detail
        .reviews
        .iter()
        .filter(|review| review.resolved != Some(true))
        .count();

    let toggle_breakpoint = {
        let breakpoints = breakpoints.clone();
        Callback::from(move |line_number: u16| {
            let mut next = (*breakpoints).clone();
            if let Some(index) = next.iter().position(|value| *value == line_number) {
                next.remove(index);
            } else {
                next.push(line_number);
                next.sort_unstable();
            }
            breakpoints.set(next);
        })
    };

    let on_close = {
        let on_close = props.on_close.clone();
        Callback::from(move |_| on_close.emit(()))
    };

    html! {
        <div class="detail-panel">
            <div class="detail-panel__header">
                <div class="detail-panel__hero">
                    <div class="detail-panel__hero-ring">
                        <Ring value={props.detail.code_coverage} size={28} stroke_width={2.5} color={VIOLET.to_string()} />
                        <div class="detail-panel__hero-dot">
                            <Dot color={VIOLET.to_string()} size={5} glow={true} pulse={true} />
                        </div>
                    </div>
                    <div>
                        <div class="detail-panel__title">{props.detail.title.clone()}</div>
                        <div class="detail-panel__meta">
                            <span><span style={format!("color:{ORANGE};")}>{"⑂"}</span>{format!(" {}", props.detail.branch)}</span>
                            <span>
                                <span style={format!("color:{LIME};")}>{format!("+{}", props.detail.added_lines)}</span>
                                {" "}
                                <span style={format!("color:{ROSE};")}>{format!("-{}", props.detail.removed_lines)}</span>
                            </span>
                        </div>
                    </div>
                </div>
                <Badge color={MUTED.to_string()} icon={Some(AttrValue::from("⎋"))} onclick={Some(on_close)}>{"ESC"}</Badge>
            </div>

            <div class="detail-panel__quick-actions">
                { action_chip("▶", "Run All Tests", "run-all-tests", props) }
                { action_chip(if props.pending_action.as_deref() == Some("generate-tests") { "…" } else { "⚡" }, if props.pending_action.as_deref() == Some("generate-tests") { "Generating..." } else { "Gen Tests" }, "generate-tests", props) }
                { action_chip("⊙", "Debug Failed", "start-debug", props) }
                {
                    {
                        let tab = tab.clone();
                        let onclick = Callback::from(move |_| tab.set("coverage".to_string()));
                        html! { <button type="button" class="action-chip" {onclick}><span>{"▦"}</span>{"Coverage Map"}</button> }
                    }
                }
                { action_chip("✦", "AI Fix All", "apply-fix", props) }
            </div>

            <div class="detail-panel__tabs">
                { for [
                    ("code", "Code", "{ }", CYAN, None),
                    ("test", "Tests", "◆", LIME, Some(format!("{passing_tests}/{}", props.detail.tests.len()))),
                    ("debug", "Debug", "⊙", ROSE, None),
                    ("coverage", "Coverage", "▦", ORANGE, None),
                    ("review", "Review", "◎", GOLD, Some(open_reviews.to_string())),
                    ("cicd", "CI/CD", "▶", BLUE, None),
                ].into_iter().map(|(id, label, icon, color, count)| {
                    let current = (*tab).clone();
                    let tab_handle = tab.clone();
                    let id_string = id.to_string();
                    let onclick = Callback::from(move |_| tab_handle.set(id_string.clone()));
                    html! {
                        <button
                            type="button"
                            class={classes!("detail-panel__tab", (current == id).then_some("is-active"))}
                            {onclick}
                            style={format!("color:{};border-bottom-color:{};", if current == id { color } else { DIM }, if current == id { color } else { "transparent" })}
                        >
                            <span>{icon}</span>
                            {label}
                            { count.map(|value| html! { <span class="detail-panel__tab-count">{value}</span> }).unwrap_or_default() }
                        </button>
                    }
                }) }
            </div>

            <div class="detail-panel__body">
                { render_tab(&tab, &expanded_test, &breakpoints, &toggle_breakpoint, props, passing_tests, failed_tests, open_reviews) }
            </div>

            <div class="detail-panel__footer">
                <div class="detail-panel__footer-left">
                    <span>{"Tests: "}<span style={format!("color:{LIME};")}>{passing_tests}</span>{format!("/{}", props.detail.tests.len())}</span>
                    <span>{"Cov: "}<span style={format!("color:{ORANGE};")}>{format!("{}%", props.detail.coverage.lines)}</span></span>
                    <span>{"Tokens: "}<span style={format!("color:{VIOLET};")}>{"2.4k"}</span></span>
                </div>
                <span>{"Frontend · "}<span style={format!("color:{VIOLET};")}>{"Opus"}</span></span>
            </div>
        </div>
    }
}

fn action_chip(icon: &str, label: &str, action: &str, props: &DetailPanelProps) -> Html {
    let on_action = props.on_action.clone();
    let action_value = action.to_string();
    let onclick = Callback::from(move |_| on_action.emit(action_value.clone()));
    html! {
        <button type="button" class="action-chip" {onclick}>
            <span>{icon}</span>
            {label}
        </button>
    }
}

fn render_tab(
    tab: &UseStateHandle<String>,
    expanded_test: &UseStateHandle<Option<u16>>,
    breakpoints: &UseStateHandle<Vec<u16>>,
    toggle_breakpoint: &Callback<u16>,
    props: &DetailPanelProps,
    passing_tests: usize,
    failed_tests: usize,
    open_reviews: usize,
) -> Html {
    match tab.as_str() {
        "code" => html! {
            <div>
                <div class="detail-panel__subhead">
                    <div class="detail-panel__subhead-left">
                        <span style={format!("color:{CYAN};")}>{"⚛"}</span>
                        <span>{props.detail.code_file.clone()}</span>
                        <Badge color={LIME.to_string()}>{" +35 lines "}</Badge>
                        <Badge color={ORANGE.to_string()}>{format!("{}% covered", props.detail.code_coverage)}</Badge>
                    </div>
                    <div class="detail-panel__subhead-right">
                        <Badge color={MUTED.to_string()} icon={Some(AttrValue::from("◉"))}>{"Coverage"}</Badge>
                        <Badge color={MUTED.to_string()} icon={Some(AttrValue::from("⊙"))}>{"Breakpoints"}</Badge>
                    </div>
                </div>
                {
                    for props.detail.code_lines.iter().cloned().map(|line| html! {
                        <CodeRow
                            line={line.clone()}
                            breakpoint={breakpoints.contains(&line.num)}
                            active_line={props.detail.debug_session.active && line.num == props.detail.debug_session.paused_line}
                            on_toggle={toggle_breakpoint.clone()}
                        />
                    })
                }
            </div>
        },
        "test" => html! {
            <div>
                <div class="detail-panel__summary">
                    <div class="detail-panel__summary-bars">
                        { for props.detail.tests.iter().map(|test| html! {
                            <div class="detail-panel__summary-bar" style={format!("background:{};", if test.status == "pass" { LIME } else { ROSE })} />
                        })}
                    </div>
                    <span class="detail-panel__summary-title">
                        <span style={format!("color:{LIME};")}>{passing_tests}</span>{format!("/{} passing", props.detail.tests.len())}
                    </span>
                    <span style={format!("color:{};", if failed_tests > 0 { ROSE } else { LIME })}>{if failed_tests > 0 { format!("{failed_tests} failed") } else { "all passing".into() }}</span>
                    <span style={format!("color:{MUTED};")}>{"79ms"}</span>
                    <div class="spacer" />
                    {
                        {
                            let on_action = props.on_action.clone();
                            let onclick = Callback::from(move |_| on_action.emit("run-all-tests".into()));
                            html! { <Badge color={LIME.to_string()} icon={Some(AttrValue::from("▶"))} onclick={Some(onclick)}>{"Run All"}</Badge> }
                        }
                    }
                    {
                        {
                            let on_action = props.on_action.clone();
                            let onclick = Callback::from(move |_| on_action.emit("generate-tests".into()));
                            html! { <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("⚡"))} onclick={Some(onclick)}>{ if props.pending_action.as_deref() == Some("generate-tests") { "..." } else { "Gen Missing" } }</Badge> }
                        }
                    }
                </div>
                {
                    for props.detail.tests.iter().cloned().map(|test| {
                        let expanded = (**expanded_test) == Some(test.id);
                        html! {
                            <TestRow
                                test={test}
                                expanded={expanded}
                                pending_action={props.pending_action.clone()}
                                on_expand={{
                                    let expanded_test = expanded_test.clone();
                                    Callback::from(move |id: u16| {
                                        if *expanded_test == Some(id) {
                                            expanded_test.set(None);
                                        } else {
                                            expanded_test.set(Some(id));
                                        }
                                    })
                                }}
                                on_action={props.on_action.clone()}
                            />
                        }
                    })
                }
                {
                    if props.detail.generated_tests_visible {
                        html! {
                            <div class="generated-tests">
                                <div class="generated-tests__header">
                                    <span style={format!("color:{CYAN};")}>{"✦"}</span>
                                    <span>{"AI Generated Tests"}</span>
                                    <Badge color={CYAN.to_string()}>{"4 new"}</Badge>
                                    <div class="spacer" />
                                    <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("▶"))}>{"Run All New"}</Badge>
                                    <Badge color={LIME.to_string()} icon={Some(AttrValue::from("✓"))}>{"Accept All"}</Badge>
                                </div>
                                {
                                    for props.detail.generated_tests.iter().map(|test_name| html! {
                                        <div class="generated-tests__row">
                                            <div class="generated-tests__plus">{"+"}</div>
                                            <span class="generated-tests__name">{test_name.clone()}</span>
                                            <Badge color={CYAN.to_string()}>{"new"}</Badge>
                                        </div>
                                    })
                                }
                            </div>
                        }
                    } else {
                        Html::default()
                    }
                }
            </div>
        },
        "debug" => {
            if props.detail.debug_session.active {
                html! {
                    <div>
                        <DebuggerPanel detail={props.detail.clone()} on_action={props.on_action.clone()} />
                        <div class="source-banner">{format!("Source · {} · Paused at line {}", props.detail.debug_session.source_file, props.detail.debug_session.paused_line)}</div>
                        {
                            for props.detail.code_lines.iter().filter(|line| (20..=30).contains(&line.num)).cloned().map(|line| html! {
                                <CodeRow
                                    line={line.clone()}
                                    breakpoint={breakpoints.contains(&line.num)}
                                    active_line={line.num == props.detail.debug_session.paused_line}
                                    on_toggle={toggle_breakpoint.clone()}
                                />
                            })
                        }
                    </div>
                }
            } else {
                html! {
                    <div class="empty-debug">
                        <div class="empty-debug__icon">{"⊙"}</div>
                        <span class="empty-debug__title">{"No active debug session"}</span>
                        <span class="empty-debug__text">{"Click Debug on a failed test, or set breakpoints in Code tab and run again."}</span>
                        {
                            {
                                let on_action = props.on_action.clone();
                                let onclick = Callback::from(move |_| on_action.emit("start-debug".into()));
                                html! { <button type="button" class="empty-debug__button" {onclick}>{"⊙ Debug Failed Test"}</button> }
                            }
                        }
                    </div>
                }
            }
        }
        "coverage" => html! {
            <div>
                <div class="coverage-grid">
                    { for [
                        ("Statements", props.detail.coverage.statements, LIME),
                        ("Branches", props.detail.coverage.branches, ORANGE),
                        ("Functions", props.detail.coverage.functions, LIME),
                        ("Lines", props.detail.coverage.lines, ORANGE),
                    ].into_iter().map(|(label, value, color)| html! {
                        <div class="coverage-grid__item">
                            <div class="coverage-grid__ring">
                                <Ring value={value} size={40} stroke_width={3.0} color={color.to_string()} />
                                <div class="coverage-grid__center">{value}</div>
                            </div>
                            <div class="coverage-grid__label">{label}</div>
                        </div>
                    })}
                </div>
                <CoverageMap files={props.detail.coverage.files.clone()} />
                <div class="coverage-analysis">
                    <div class="coverage-analysis__header">
                        <span style={format!("color:{VIOLET};")}>{"✦"}</span>
                        <span>{"AI Coverage Analysis"}</span>
                    </div>
                    <div class="coverage-analysis__text">
                        {
                            if props.detail.coverage.analysis.is_empty() {
                                "The highest-risk uncovered branches have been closed. Remaining work is lower priority."
                            } else {
                                "Branch coverage is still the weakest area. The next candidate tests are:"
                            }
                        }
                    </div>
                    {
                        for props.detail.coverage.analysis.iter().map(|item| {
                            let color = if item.priority == "high" { ROSE } else { ORANGE };
                            html! {
                                <div class="coverage-analysis__item" style={format!("background:{};border-color:{};", alpha(color, 0.08), alpha(color, 0.16))}>
                                    <Badge color={color.to_string()}>{item.priority.clone()}</Badge>
                                    <span class="coverage-analysis__line">{item.line.clone()}</span>
                                    <span class="coverage-analysis__desc">{item.desc.clone()}</span>
                                    {
                                        {
                                            let on_action = props.on_action.clone();
                                            let onclick = Callback::from(move |_| on_action.emit("generate-tests".into()));
                                            html! { <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("⚡"))} onclick={Some(onclick)}>{"Gen Test"}</Badge> }
                                        }
                                    }
                                </div>
                            }
                        })
                    }
                </div>
            </div>
        },
        "review" => html! {
            <div class="review-pane">
                <div class="review-summary">
                    <div class="review-summary__header">
                        <span>{"◎"}</span>
                        <span>{ if open_reviews > 0 { "Changes Requested" } else { "Review Clean" } }</span>
                        <Badge color={MUTED.to_string()}>{format!("Reviewer · {}", props.detail.reviewer)}</Badge>
                    </div>
                    <div class="review-summary__text">
                        {
                            if open_reviews > 0 {
                                format!("Component structure is good. {open_reviews} actionable issue(s) remain in this lane.")
                            } else {
                                "Critical review comments are resolved. Only non-blocking polish suggestions remain.".into()
                            }
                        }
                    </div>
                </div>
                { for props.detail.reviews.iter().cloned().map(|review| html! {
                    <ReviewCard review={review} on_action={props.on_action.clone()} />
                })}
            </div>
        },
        _ => html! {
            <div class="cicd-pane">
                <div class="cicd-card">
                    <div class="cicd-card__label">{format!("Pipeline · Run #{}", props.detail.pipeline.run_number)}</div>
                    {
                        for props.detail.pipeline.steps.iter().map(|step| {
                            let color = match step.status.as_str() {
                                "pass" => LIME,
                                "warn" => ORANGE,
                                "running" => VIOLET,
                                _ => DIM,
                            };
                            html! {
                                <div class="cicd-step" style={format!("background:{};", if step.status == "running" { alpha(VIOLET, 0.08) } else if step.status == "warn" { alpha(ORANGE, 0.06) } else { "transparent".into() })}>
                                    <div class="cicd-step__status" style={format!("color:{color};background:{};", alpha(color, 0.16))}>
                                        {
                                            match step.status.as_str() {
                                                "pass" => "✓",
                                                "warn" => "⚠",
                                                "running" => "◌",
                                                _ => "·",
                                            }
                                        }
                                    </div>
                                    <span class="cicd-step__name">{format!("{} {}", pipeline_icon(&step.icon), step.name)}</span>
                                    { step.detail.as_ref().map(|detail| html! { <span class="cicd-step__detail">{detail.clone()}</span> }).unwrap_or_default() }
                                    <span class="cicd-step__time">{step.time.clone()}</span>
                                    { if step.status == "running" { html! { <Dot color={VIOLET.to_string()} size={4} pulse={true} /> } } else { Html::default() } }
                                </div>
                            }
                        })
                    }
                </div>
                <div class="cicd-card">
                    <div class="cicd-card__label">{"Test Results"}</div>
                    <div class="cicd-card__metrics">
                        {
                            for [
                                ("Total", props.detail.pipeline.totals.total.to_string(), MUTED),
                                ("Passed", props.detail.pipeline.totals.passed.to_string(), LIME),
                                ("Failed", props.detail.pipeline.totals.failed.to_string(), ROSE),
                                ("Coverage", format!("{}%", props.detail.pipeline.totals.coverage), CYAN),
                            ].into_iter().map(|(label, value, color)| html! {
                                <div class="cicd-card__metric">
                                    <div class="cicd-card__value" style={format!("color:{color};")}>{value}</div>
                                    <div class="cicd-card__metric-label">{label}</div>
                                </div>
                            })
                        }
                    </div>
                </div>
                <div class="cicd-card">
                    <div class="cicd-card__label">{"Deploy Preview"}</div>
                    <div class="cicd-card__deploy">
                        <span style={format!("color:{BLUE};")}>{"▲"}</span>
                        <span>{props.detail.pipeline.deploy_url.clone()}</span>
                    </div>
                    <div class="cicd-card__hint">{format!("Auto-deployed on every commit · Last: {}", props.detail.pipeline.deploy_age)}</div>
                </div>
            </div>
        },
    }
}

#[derive(Properties, PartialEq)]
struct CodeRowProps {
    line: CodeLine,
    breakpoint: bool,
    active_line: bool,
    on_toggle: Callback<u16>,
}

#[function_component(CodeRow)]
fn code_row(props: &CodeRowProps) -> Html {
    let on_toggle = {
        let on_toggle = props.on_toggle.clone();
        let num = props.line.num;
        Callback::from(move |_| on_toggle.emit(num))
    };
    let coverage_color = match props.line.covered {
        Some(true) => LIME.to_string(),
        Some(false) => alpha(ROSE, 0.55),
        None => "transparent".into(),
    };

    html! {
        <div class={classes!(
            "code-row",
            props.active_line.then_some("is-active"),
            (props.line.added == Some(true)).then_some("is-added"),
            (props.line.removed == Some(true)).then_some("is-removed"),
            (props.line.highlight == Some(true)).then_some("is-highlighted"),
            props.breakpoint.then_some("has-breakpoint"),
        )}>
            <div class="code-row__coverage" style={format!("background:{coverage_color};")} />
            <button type="button" class="code-row__breakpoint" onclick={on_toggle}>{ if props.breakpoint { "●" } else { "" } }</button>
            <span class="code-row__number">{props.line.num}</span>
            <span class="code-row__diffmark" style={format!("color:{};", if props.line.added == Some(true) { LIME } else { ROSE })}>
                {
                    if props.line.added == Some(true) {
                        "+"
                    } else if props.line.removed == Some(true) {
                        "−"
                    } else {
                        ""
                    }
                }
            </span>
            <span class="code-row__text">{props.line.code.clone()}</span>
            { if props.active_line { html! { <span class="code-row__paused">{"◀ paused"}</span> } } else { Html::default() } }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct TestRowProps {
    test: DashboardTest,
    expanded: bool,
    pending_action: Option<String>,
    on_expand: Callback<u16>,
    on_action: Callback<String>,
}

#[function_component(TestRow)]
fn test_row(props: &TestRowProps) -> Html {
    let status_color = if props.test.status == "pass" {
        LIME
    } else if props.test.status == "fail" {
        ROSE
    } else {
        DIM
    };
    let on_expand = {
        let on_expand = props.on_expand.clone();
        let id = props.test.id;
        Callback::from(move |_| on_expand.emit(id))
    };
    let stop_click = Callback::from(|event: MouseEvent| event.stop_propagation());

    html! {
        <div class="test-row">
            <div class="test-row__header" onclick={on_expand} style={format!("background:{};", if props.expanded { alpha(status_color, 0.08) } else { "transparent".into() })}>
                <div class="test-row__status" style={format!("color:{status_color};background:{};border-color:{};", alpha(status_color, 0.14), alpha(status_color, 0.24))}>
                    { if props.test.status == "pass" { "✓" } else if props.test.status == "fail" { "✗" } else { "·" } }
                </div>
                <span class="test-row__name">{props.test.name.clone()}</span>
                { props.test.duration.as_ref().map(|duration| html! { <span class="test-row__duration">{duration.clone()}</span> }).unwrap_or_default() }
                <div class="test-row__actions" onclick={stop_click}>
                    {
                        {
                            let on_action = props.on_action.clone();
                            let onclick = Callback::from(move |_| on_action.emit("run-all-tests".into()));
                            html! { <Badge color={VIOLET.to_string()} icon={Some(AttrValue::from("▶"))} onclick={Some(onclick)}>{"Run"}</Badge> }
                        }
                    }
                    {
                        if props.test.status == "fail" {
                            let on_action = props.on_action.clone();
                            let onclick = Callback::from(move |_| on_action.emit("start-debug".into()));
                            html! { <Badge color={ROSE.to_string()} icon={Some(AttrValue::from("⊙"))} onclick={Some(onclick)}>{"Debug"}</Badge> }
                        } else {
                            Html::default()
                        }
                    }
                    {
                        if props.test.status == "fail" {
                            let on_action = props.on_action.clone();
                            let onclick = Callback::from(move |_| on_action.emit("apply-fix".into()));
                            html! { <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("⚡"))} onclick={Some(onclick)}>{ if props.pending_action.as_deref() == Some("apply-fix") { "Fixing..." } else { "AI Fix" } }</Badge> }
                        } else {
                            Html::default()
                        }
                    }
                </div>
            </div>
            {
                if props.expanded {
                    html! {
                        <div class="test-row__body">
                            {
                                props.test.code.as_ref().map(|lines| html! {
                                    <div class="code-preview">
                                        <div class="code-preview__header">
                                            <span>{props.test.file.clone()}</span>
                                            <Badge color={MUTED.to_string()} icon={Some(AttrValue::from("✎"))}>{"Edit"}</Badge>
                                        </div>
                                        {
                                            for lines.iter().map(|line| html! {
                                                <div class="code-preview__line" style={format!("background:{};", if line.hl == Some(true) { alpha(ROSE, 0.08) } else { "transparent".into() })}>
                                                    <span class="code-preview__number">{line.n}</span>
                                                    {line.t.clone()}
                                                </div>
                                            })
                                        }
                                    </div>
                                }).unwrap_or_default()
                            }
                            {
                                if props.test.status == "fail" {
                                    props.test.error.as_ref().map(|error| html! {
                                        <div class="panel-alert" style={format!("background:{};border-color:{};", alpha(ROSE, 0.10), alpha(ROSE, 0.22))}>
                                            <div class="panel-alert__label" style={format!("color:{ROSE};")}>{"Error Output"}</div>
                                            <pre class="panel-alert__pre" style={format!("color:{ROSE};")}>{error.clone()}</pre>
                                        </div>
                                    }).unwrap_or_default()
                                } else {
                                    Html::default()
                                }
                            }
                            {
                                props.test.ai_analysis.as_ref().map(|analysis| html! {
                                    <div class="panel-analysis">
                                        <div class="panel-analysis__header">
                                            <span class="panel-analysis__star">{"✦"}</span>
                                            <span>{"AI Root Cause Analysis"}</span>
                                        </div>
                                        <div class="panel-analysis__text">{analysis.clone()}</div>
                                        {
                                            props.test.fix.as_ref().map(|fix| {
                                                let on_action = props.on_action.clone();
                                                let onclick = Callback::from(move |_| on_action.emit("apply-fix".into()));
                                                html! {
                                                    <div class="panel-analysis__fix">
                                                        <div class="panel-analysis__label">{"Suggested Fix"}</div>
                                                        <pre class="panel-analysis__pre">{fix.clone()}</pre>
                                                        <div class="panel-analysis__actions">
                                                            <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("⚡"))} onclick={Some(onclick)}>{"Apply Fix & Re-run"}</Badge>
                                                            <Badge color={MUTED.to_string()} icon={Some(AttrValue::from("◎"))}>{"Review Diff First"}</Badge>
                                                        </div>
                                                    </div>
                                                }
                                            }).unwrap_or_default()
                                        }
                                    </div>
                                }).unwrap_or_default()
                            }
                            {
                                if props.test.status == "pass" {
                                    props.test.asserts.as_ref().map(|asserts| html! {
                                        <div class="assert-list">
                                            { for asserts.iter().map(|assertion| html! {
                                                <div class="assert-list__item">
                                                    <span style={format!("color:{LIME};")}>{"✓"}</span>
                                                    <span>{assertion.clone()}</span>
                                                </div>
                                            })}
                                        </div>
                                    }).unwrap_or_default()
                                } else {
                                    Html::default()
                                }
                            }
                        </div>
                    }
                } else {
                    Html::default()
                }
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct DebuggerPanelProps {
    detail: DetailPanelState,
    on_action: Callback<String>,
}

#[function_component(DebuggerPanel)]
fn debugger_panel(props: &DebuggerPanelProps) -> Html {
    let active_frame = use_state(|| 0usize);

    html! {
        <div class="debugger-panel">
            <div class="debugger-panel__toolbar">
                <Dot color={GOLD.to_string()} size={6} glow={true} pulse={true} />
                <span class="debugger-panel__title">{"Debugger Paused"}</span>
                <div class="spacer" />
                {
                    for ["▶ Continue", "⤵ Step Over", "↓ Step In", "↑ Step Out", "■ Stop"].into_iter().enumerate().map(|(index, label)| html! {
                        <button
                            type="button"
                            class="debugger-panel__button"
                            style={format!(
                                "background:{};border-color:{};color:{};",
                                alpha(if index == 0 { LIME } else { MUTED }, 0.08),
                                alpha(if index == 0 { LIME } else { MUTED }, 0.18),
                                if index == 0 { LIME } else { MUTED }
                            )}
                        >
                            {label}
                        </button>
                    })
                }
                {
                    {
                        let on_action = props.on_action.clone();
                        let onclick = Callback::from(move |_| on_action.emit("stop-debug".into()));
                        html! { <button type="button" class="debugger-panel__close" {onclick}>{"×"}</button> }
                    }
                }
            </div>
            <div class="debugger-panel__split">
                <div class="debugger-panel__pane">
                    <div class="debugger-panel__label">{"Call Stack"}</div>
                    {
                        for props.detail.debug_session.frames.iter().enumerate().map(|(index, frame)| {
                            let active = *active_frame == index;
                            let active_frame_handle = active_frame.clone();
                            let onclick = Callback::from(move |_| active_frame_handle.set(index));
                            html! {
                                <button type="button" class={classes!("debugger-panel__frame", active.then_some("is-active"))} {onclick}>
                                    <span class="debugger-panel__file">{format!("{}:{}", frame.file, frame.line)}</span>
                                    <span class="debugger-panel__fn">{frame.fn_name.clone()}</span>
                                </button>
                            }
                        })
                    }
                </div>
                <div class="debugger-panel__pane">
                    <div class="debugger-panel__label">{"Variables"}</div>
                    {
                        for props.detail.debug_session.scopes.iter().map(|scope| html! {
                            <>
                                <div class="debugger-panel__scope">{scope.name.clone()}</div>
                                {
                                    for scope.vars.iter().map(|variable| html! {
                                        <div class="debugger-panel__var">
                                            <span class="debugger-panel__var-name">{variable.name.clone()}</span>
                                            <span class={classes!("debugger-panel__var-value", (variable.changed == Some(true)).then_some("is-changed"))}>{variable.value.clone()}</span>
                                            { if variable.changed == Some(true) { html! { <span class="debugger-panel__changed">{"◆"}</span> } } else { Html::default() } }
                                        </div>
                                    })
                                }
                            </>
                        })
                    }
                </div>
            </div>
            <div class="debugger-panel__console">
                <div class="debugger-panel__label">{"Debug Console"}</div>
                {
                    for props.detail.debug_session.console_lines.iter().map(|line| {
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
                        html! {
                            <div class="debugger-panel__console-line" style={format!("color:{color};")}>
                                <span class="debugger-panel__console-prefix">{prefix}</span>
                                {line.text.clone()}
                            </div>
                        }
                    })
                }
                <div class="debugger-panel__input">
                    <span style={format!("color:{CYAN};")}>{"›"}</span>
                    <input placeholder="Evaluate expression..." />
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct CoverageMapProps {
    files: Vec<CoverageFile>,
}

#[function_component(CoverageMap)]
fn coverage_map(props: &CoverageMapProps) -> Html {
    html! {
        <div class="coverage-map">
            <div class="coverage-map__header">
                <div class="coverage-map__title">{"Coverage Heatmap"}</div>
                <div class="coverage-map__legend">
                    <span><span style={format!("color:{LIME};")}>{"■"}</span>{" covered"}</span>
                    <span><span style={format!("color:{ROSE};")}>{"■"}</span>{" uncovered"}</span>
                    <span><span style={format!("color:{DIM};")}>{"■"}</span>{" n/a"}</span>
                </div>
            </div>
            {
                for props.files.iter().map(|file| html! {
                    <div class="coverage-map__file">
                        <div class="coverage-map__row">
                            <span class="coverage-map__name">{file.name.clone()}</span>
                            <span class="coverage-map__percent" style={format!("color:{};", if file.cov > 80 { LIME } else if file.cov > 50 { ORANGE } else { ROSE })}>{format!("{}%", file.cov)}</span>
                        </div>
                        <div class="coverage-map__bars">
                            {
                                for file.map.iter().map(|entry| {
                                    let color = match entry {
                                        Some(1) => alpha(LIME, 0.44),
                                        Some(0) => alpha(ROSE, 0.36),
                                        _ => alpha(DIM, 0.18),
                                    };
                                    html! { <div class="coverage-map__bar" style={format!("background:{color};")} /> }
                                })
                            }
                        </div>
                        { file.uncov.as_ref().map(|uncov| html! { <div class="coverage-map__uncov">{format!("Uncovered: {uncov}")}</div> }).unwrap_or_default() }
                    </div>
                })
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ReviewCardProps {
    review: ReviewItem,
    on_action: Callback<String>,
}

#[function_component(ReviewCard)]
fn review_card(props: &ReviewCardProps) -> Html {
    let tone = if props.review.resolved == Some(true) {
        LIME
    } else if props.review.severity == "critical" {
        ROSE
    } else {
        BLUE
    };

    html! {
        <div class="review-card">
            <div class="review-card__header">
                <div class="review-card__icon" style={format!("color:{tone};background:{};border-color:{};", alpha(tone, 0.16), alpha(tone, 0.24))}>
                    {
                        if props.review.resolved == Some(true) {
                            "✓"
                        } else if props.review.severity == "critical" {
                            "!"
                        } else {
                            "?"
                        }
                    }
                </div>
                <span class="review-card__file">{format!("{}:{}", props.review.file, props.review.line)}</span>
                <Badge color={tone.to_string()}>{ if props.review.resolved == Some(true) { "resolved".into() } else { props.review.severity.clone() } }</Badge>
            </div>
            <div class="review-card__text">{props.review.comment.clone()}</div>
            <div class="review-card__fix" style={format!("color:{tone};")}>{props.review.fix.clone()}</div>
            {
                if props.review.resolved == Some(true) {
                    Html::default()
                } else {
                    let on_fix = {
                        let on_action = props.on_action.clone();
                        Callback::from(move |_| on_action.emit("apply-fix".into()))
                    };
                    let on_run = {
                        let on_action = props.on_action.clone();
                        Callback::from(move |_| on_action.emit("run-all-tests".into()))
                    };
                    html! {
                        <div class="review-card__actions">
                            <Badge color={CYAN.to_string()} icon={Some(AttrValue::from("⚡"))} onclick={Some(on_fix)}>{"Apply Fix"}</Badge>
                            <Badge color={LIME.to_string()} icon={Some(AttrValue::from("▶"))} onclick={Some(on_run)}>{"Apply & Re-test"}</Badge>
                        </div>
                    }
                }
            }
        </div>
    }
}
