use dashboard_contracts::{DashboardState, DashboardTask};
use gloo_timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew::TargetCast;

use crate::api::{dispatch_dashboard_action, fetch_dashboard};
use crate::components::detail_panel::DetailPanel;
use crate::components::primitives::Badge;
use crate::components::task_graph::TaskGraph;
use crate::ui::{format_elapsed, CYAN, DIM, LIME, MUTED, ORANGE, ROSE, VIOLET};

fn infer_action_from_prompt(input: &str) -> Option<&'static str> {
    let normalized = input.to_lowercase();
    if normalized.contains("调试") || normalized.contains("debug") {
        Some("start-debug")
    } else if normalized.contains("覆盖") || normalized.contains("coverage") || normalized.contains("测试") {
        Some("generate-tests")
    } else if normalized.contains("修复") || normalized.contains("fix") {
        Some("apply-fix")
    } else if normalized.contains("跑") || normalized.contains("run") {
        Some("run-all-tests")
    } else {
        None
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let dashboard = use_state(|| Option::<DashboardState>::None);
    let selected_id = use_state(|| Option::<String>::None);
    let input_text = use_state(String::new);
    let elapsed = use_state(|| 0u16);
    let error = use_state(|| Option::<String>::None);
    let pending_action = use_state(|| Option::<String>::None);

    {
        let dashboard = dashboard.clone();
        let selected_id = selected_id.clone();
        let elapsed = elapsed.clone();
        let error = error.clone();

        use_effect_with((), move |_| {
            spawn_local(async move {
                match fetch_dashboard().await {
                    Ok(state) => {
                        elapsed.set(state.elapsed_seconds);
                        selected_id.set(Some(state.selected_task_id.clone()));
                        dashboard.set(Some(state));
                    }
                    Err(message) => error.set(Some(message)),
                }
            });

            || ()
        });
    }

    {
        let dashboard_loaded = dashboard.is_some();
        let elapsed = elapsed.clone();
        use_effect_with(dashboard_loaded, move |loaded| {
            let interval = if *loaded {
                Some(Interval::new(1000, move || {
                    elapsed.set((*elapsed).saturating_add(1));
                }))
            } else {
                None
            };

            move || drop(interval)
        });
    }

    let handle_action = {
        let dashboard = dashboard.clone();
        let selected_id = selected_id.clone();
        let pending_action = pending_action.clone();
        let error = error.clone();
        Callback::from(move |action: String| {
            pending_action.set(Some(action.clone()));
            error.set(None);

            let dashboard = dashboard.clone();
            let selected_id = selected_id.clone();
            let pending_action = pending_action.clone();
            let error = error.clone();
            spawn_local(async move {
                match dispatch_dashboard_action(&action).await {
                    Ok(state) => {
                        if matches!(action.as_str(), "start-debug" | "generate-tests" | "apply-fix") {
                            selected_id.set(Some("cards".into()));
                        }
                        dashboard.set(Some(state));
                    }
                    Err(message) => error.set(Some(message)),
                }
                pending_action.set(None);
            });
        })
    };

    let selected_task = dashboard
        .as_ref()
        .and_then(|state| {
            selected_id
                .as_ref()
                .and_then(|id| state.tasks.iter().find(|task| task.id == *id).cloned())
        });

    let on_prompt_submit = {
        let input_text = input_text.clone();
        let handle_action = handle_action.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if let Some(action) = infer_action_from_prompt(&input_text) {
                handle_action.emit(action.into());
            }
            input_text.set(String::new());
        })
    };

    let on_input = {
        let input_text = input_text.clone();
        Callback::from(move |event: InputEvent| {
            let value = event.target_unchecked_into::<HtmlInputElement>().value();
            input_text.set(value);
        })
    };

    if error.is_some() && dashboard.is_none() {
        return html! {
            <div class="screen-state">
                <div class="screen-state__panel">
                    <div class="screen-state__title">{"Failed to load OmniTerm Nexus"}</div>
                    <div class="screen-state__message">{error.as_ref().cloned().unwrap_or_default()}</div>
                </div>
            </div>
        };
    }

    if let Some(state) = dashboard.as_ref() {
        return html! {
            <div class="app-shell">
                <div class="title-bar">
                    <div class="title-bar__traffic">
                        { for ["#ff5f57", "#ffbd2e", "#28c840"].into_iter().map(|color| html! {
                            <span class="title-bar__dot" style={format!("background:{color};")} />
                        })}
                    </div>

                    <div class="title-bar__brand">
                        <div class="title-bar__logo">{"N"}</div>
                        <span class="title-bar__name">{state.product_name.clone()}</span>
                        <Badge color={CYAN.to_string()} glow={true}>{state.badge_label.clone()}</Badge>
                    </div>

                    <div class="title-bar__summary">
                        <span style={format!("color:{CYAN};")}>{format!("{} done", state.summary.done)}</span>
                        <span style={format!("color:{VIOLET};")}>{format!("{} active", state.summary.running)}</span>
                        <span style={format!("color:{DIM};")}>{"·"}</span>
                        <span style={format!("color:{LIME};")}>{format!("{}/{} tests", state.summary.passed, state.summary.total)}</span>
                        <span style={format!("color:{};", if state.summary.failed > 0 { ROSE } else { LIME })}>
                            { if state.summary.failed > 0 { format!("{} fail", state.summary.failed) } else { "green".into() } }
                        </span>
                        <span style={format!("color:{ORANGE};")}>{format!("cov {}%", state.summary.coverage)}</span>
                    </div>

                    <div class="title-bar__meta">
                        <span style={format!("color:{MUTED};")}>{state.spend_label.clone()}</span>
                        <span style={format!("color:{DIM};")}>{format_elapsed(*elapsed)}</span>
                    </div>
                </div>

                {
                    error.as_ref().map(|message| html! {
                        <div class="inline-error" style={format!("background:rgba(240,96,122,0.08);border-bottom-color:rgba(240,96,122,0.2);")}>{message.clone()}</div>
                    }).unwrap_or_default()
                }

                <div class="workspace-shell">
                    <div class="workspace-shell__canvas">
                        <TaskGraph
                            tasks={state.tasks.clone()}
                            connections={state.connections.clone()}
                            selected_id={(*selected_id).clone()}
                            on_select={{
                                let selected_id = selected_id.clone();
                                Callback::from(move |id: String| selected_id.set(Some(id)))
                            }}
                        />
                    </div>

                    {
                        selected_task.map(|task| {
                            if task.id == "cards" {
                                html! {
                                    <div class="workspace-shell__panel">
                                        <DetailPanel
                                            detail={state.detail.clone()}
                                            pending_action={(*pending_action).clone()}
                                            on_action={handle_action.clone()}
                                            on_close={{
                                                let selected_id = selected_id.clone();
                                                Callback::from(move |_| selected_id.set(None))
                                            }}
                                        />
                                    </div>
                                }
                            } else {
                                html! {
                                    <div class="workspace-shell__panel">
                                        <TaskSpotlight task={task} />
                                    </div>
                                }
                            }
                        }).unwrap_or_default()
                    }
                </div>

                <form class="composer" onsubmit={on_prompt_submit}>
                    <div class="composer__input-shell">
                        <span class="composer__icon">{"⚡"}</span>
                        <input
                            value={(*input_text).clone()}
                            oninput={on_input}
                            placeholder="'给这个组件加测试' · '调试第24行' · '覆盖率提到90%'..."
                        />
                        <span class="composer__shortcut">{"⌘↵"}</span>
                    </div>
                    <button type="submit" class="composer__button">{"Send"}</button>
                </form>
            </div>
        };
    }

    html! {
        <div class="screen-state">
            <div class="screen-state__panel">
                <div class="screen-state__title">{"Booting dashboard graph"}</div>
                <div class="screen-state__message">{"Connecting frontend to the OmniTerm local daemon..."}</div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct TaskSpotlightProps {
    task: DashboardTask,
}

#[function_component(TaskSpotlight)]
fn task_spotlight(props: &TaskSpotlightProps) -> Html {
    let status_color = match props.task.status.as_str() {
        "done" => CYAN,
        "running" => VIOLET,
        _ => MUTED,
    };

    html! {
        <aside class="spotlight-panel">
            <div class="spotlight-panel__header">
                <div>
                    <div class="spotlight-panel__eyebrow">{format!("{} Lane", props.task.agent)}</div>
                    <div class="spotlight-panel__title">{props.task.title.clone()}</div>
                </div>
                <Badge color={status_color.to_string()}>{props.task.status.clone()}</Badge>
            </div>
            <p class="spotlight-panel__desc">{props.task.desc.clone()}</p>

            {
                props.task.git.as_ref().map(|git| html! {
                    <div class="spotlight-panel__section">
                        <div class="spotlight-panel__label">{"Git"}</div>
                        <div class="spotlight-panel__value">{git.branch.clone()}</div>
                    </div>
                }).unwrap_or_default()
            }
            {
                props.task.ts.as_ref().map(|snapshot| html! {
                    <div class="spotlight-panel__section">
                        <div class="spotlight-panel__label">{"Test Snapshot"}</div>
                        <div class="spotlight-panel__stats">
                            <div class="spotlight-panel__stat"><span style={format!("color:{LIME};")}>{snapshot.pass}</span><span>{"pass"}</span></div>
                            <div class="spotlight-panel__stat"><span style={format!("color:{};", if snapshot.fail > 0 { ROSE } else { DIM })}>{snapshot.fail}</span><span>{"fail"}</span></div>
                            <div class="spotlight-panel__stat"><span style={format!("color:{ORANGE};")}>{format!("{}%", snapshot.cov)}</span><span>{"coverage"}</span></div>
                        </div>
                    </div>
                }).unwrap_or_default()
            }
            {
                props.task.live.as_ref().map(|live| html! {
                    <div class="spotlight-panel__section">
                        <div class="spotlight-panel__label">{"Live Metrics"}</div>
                        <div class="spotlight-panel__metric-list">
                            { for live.iter().map(|metric| html! {
                                <div class="spotlight-panel__metric">
                                    <span>{metric.label.clone()}</span>
                                    <strong style={format!("color:{};", metric.color)}>{metric.value.clone()}</strong>
                                </div>
                            })}
                        </div>
                    </div>
                }).unwrap_or_default()
            }

            <div class="spotlight-panel__hint">
                {"只有 `Metric Cards` 实现了完整 detail inspector。其他节点目前展示任务摘要，便于继续扩展成多 lane 面板。"}
            </div>
        </aside>
    }
}
