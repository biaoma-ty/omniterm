use std::collections::HashMap;

use dashboard_contracts::{DashboardConnection, DashboardTask};
use yew::prelude::*;

use crate::components::primitives::{Badge, Dot, Ring, Spark};
use crate::ui::{agent_color, alpha, task_status_color, CYAN, LIME, MUTED, ROSE, VIOLET};

#[derive(Properties, PartialEq)]
pub struct TaskGraphProps {
    pub tasks: Vec<DashboardTask>,
    pub connections: Vec<DashboardConnection>,
    pub selected_id: Option<String>,
    pub on_select: Callback<String>,
}

#[function_component(TaskGraph)]
pub fn task_graph(props: &TaskGraphProps) -> Html {
    let task_map = props
        .tasks
        .iter()
        .cloned()
        .map(|task| (task.id.clone(), task))
        .collect::<HashMap<_, _>>();

    html! {
        <div class="dag-shell">
            <div class="dag-shell__halo" />
            <div class="dag-shell__grid" />
            <div class="dag-stage">
                <svg class="dag-lines" width="100%" height="100%">
                    <defs>
                        <linearGradient id="dag-done" x1="0" y1="0" x2="1" y2="0">
                            <stop offset="0%" stop-color={CYAN} stop-opacity="0.5" />
                            <stop offset="100%" stop-color={CYAN} stop-opacity="0.15" />
                        </linearGradient>
                        <linearGradient id="dag-active" x1="0" y1="0" x2="1" y2="0">
                            <stop offset="0%" stop-color={VIOLET} stop-opacity="0.8" />
                            <stop offset="100%" stop-color={CYAN} stop-opacity="0.6" />
                        </linearGradient>
                        <filter id="dag-glow">
                            <feGaussianBlur stdDeviation="2.5" result="blur" />
                            <feMerge>
                                <feMergeNode in="blur" />
                                <feMergeNode in="SourceGraphic" />
                            </feMerge>
                        </filter>
                    </defs>
                    {
                        for props.connections.iter().enumerate().filter_map(|(index, connection)| {
                            let from_task = task_map.get(&connection.from)?;
                            let to_task = task_map.get(&connection.to)?;
                            let x1 = from_task.x + from_task.w.unwrap_or(200);
                            let y1 = from_task.y + from_task.nh.unwrap_or(130) / 2;
                            let x2 = to_task.x;
                            let y2 = to_task.y + to_task.nh.unwrap_or(130) / 2;
                            let gap = x2 as i32 - x1 as i32;
                            let cx1 = x1 as i32 + ((gap as f32 * 0.4).max(25.0) as i32);
                            let cx2 = x2 as i32 - ((gap as f32 * 0.4).max(25.0) as i32);
                            let path_id = format!("dag-path-{index}");
                            let active = connection.state == "active";
                            let done = connection.state == "done";
                            let stroke = if done {
                                "url(#dag-done)".into()
                            } else if active {
                                "url(#dag-active)".into()
                            } else {
                                alpha(MUTED, 0.18)
                            };

                            Some(html! {
                                <g key={path_id.clone()}>
                                    <path
                                        id={path_id.clone()}
                                        d={format!("M{x1},{y1} C{cx1},{y1} {cx2},{y2} {x2},{y2}")}
                                        fill="none"
                                        stroke={stroke}
                                        stroke-width={if active { "2" } else { "1.5" }}
                                        stroke-dasharray={if connection.state == "pending" { "5 5" } else { "" }}
                                        filter={if active { "url(#dag-glow)" } else { "" }}
                                    />
                                    {
                                        if active {
                                            html! {
                                                <>
                                                    <circle r="2" fill={VIOLET}>
                                                        <animateMotion dur="2s" repeatCount="indefinite">
                                                            <mpath href={format!("#{path_id}")} />
                                                        </animateMotion>
                                                    </circle>
                                                    <circle r="1.5" fill={CYAN} opacity="0.6">
                                                        <animateMotion dur="2s" repeatCount="indefinite" begin="0.6s">
                                                            <mpath href={format!("#{path_id}")} />
                                                        </animateMotion>
                                                    </circle>
                                                </>
                                            }
                                        } else {
                                            Html::default()
                                        }
                                    }
                                </g>
                            })
                        })
                    }
                </svg>
                {
                    for props.tasks.iter().cloned().map(|task| {
                        let selected = props.selected_id.as_ref() == Some(&task.id);
                        html! {
                            <TaskCard
                                task={task}
                                selected={selected}
                                on_select={props.on_select.clone()}
                            />
                        }
                    })
                }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct TaskCardProps {
    task: DashboardTask,
    selected: bool,
    on_select: Callback<String>,
}

#[function_component(TaskCard)]
fn task_card(props: &TaskCardProps) -> Html {
    let status_color = task_status_color(&props.task.status);
    let agent_color = agent_color(&props.task.agent);
    let progress = props
        .task
        .progress
        .unwrap_or_else(|| if props.task.status == "done" { 100 } else { 0 });
    let style = format!(
        "left:{}px;top:{}px;width:{}px;--status-color:{};--agent-color:{};",
        props.task.x,
        props.task.y,
        props.task.w.unwrap_or(200),
        status_color,
        agent_color
    );
    let onclick = {
        let on_select = props.on_select.clone();
        let id = props.task.id.clone();
        Callback::from(move |_| on_select.emit(id.clone()))
    };

    html! {
        <button
            type="button"
            class={classes!(
                "dag-node",
                props.selected.then_some("is-selected"),
                (props.task.status == "running").then_some("is-running"),
                (props.task.status == "queued").then_some("is-queued"),
            )}
            {onclick}
            style={style}
        >
            <div class="dag-node__frame">
                <div class="dag-node__accent" />
                <div class="dag-node__content">
                    <div class="dag-node__header">
                        <div class="dag-node__ring">
                            <Ring value={progress} size={24} stroke_width={2.0} color={status_color.to_string()} />
                            <div class="dag-node__ring-center">
                                <Dot
                                    color={status_color.to_string()}
                                    size={4}
                                    pulse={props.task.status == "running"}
                                    glow={props.task.status == "running"}
                                />
                            </div>
                        </div>
                        <span class="dag-node__title">{props.task.title.clone()}</span>
                        <span class="dag-node__agent">{props.task.agent.chars().next().unwrap_or('?')}</span>
                    </div>

                    <div class="dag-node__desc">{props.task.desc.clone()}</div>

                    {
                        props.task.git.as_ref().map(|git| html! {
                            <div class="dag-node__git">
                                <span class="dag-node__git-mark">{"⑂"}</span>
                                <span class="dag-node__git-branch">{git.branch.clone()}</span>
                                {
                                    if git.merged == Some(true) {
                                        html! { <Badge color={CYAN.to_string()}>{"merged"}</Badge> }
                                    } else {
                                        Html::default()
                                    }
                                }
                                {
                                    if git.review == Some(true) {
                                        html! { <Badge color={LIME.to_string()}>{"PR"}</Badge> }
                                    } else {
                                        Html::default()
                                    }
                                }
                            </div>
                        }).unwrap_or_default()
                    }

                    {
                        props.task.ts.as_ref().map(|snapshot| {
                            let color = if snapshot.fail > 0 { ROSE } else { LIME };
                            html! {
                                <div
                                    class="dag-node__tests"
                                    style={format!(
                                        "background:{};border-color:{};",
                                        alpha(color, 0.08),
                                        alpha(color, 0.14),
                                    )}
                                >
                                    <span style={format!("color:{color};")}>{ if snapshot.fail > 0 { "◆" } else { "✓" } }</span>
                                    <span style={format!("color:{LIME};")}>{format!("{} pass", snapshot.pass)}</span>
                                    {
                                        if snapshot.fail > 0 {
                                            html! { <span style={format!("color:{ROSE};")}>{format!("{} fail", snapshot.fail)}</span> }
                                        } else {
                                            Html::default()
                                        }
                                    }
                                    <span class="dag-node__muted">{format!("cov {}%", snapshot.cov)}</span>
                                </div>
                            }
                        }).unwrap_or_default()
                    }

                    {
                        if props.task.status == "running" {
                            props.task.live.as_ref().map(|live| html! {
                                <div class="dag-node__live">
                                    {
                                        for live.iter().map(|metric| html! {
                                            <div class="dag-node__live-item">
                                                <div class="dag-node__live-label">{metric.label.clone()}</div>
                                                <div class="dag-node__live-value">
                                                    <span style={format!("color:{};", metric.color)}>{metric.value.clone()}</span>
                                                    {
                                                        metric.spark.as_ref().map(|spark| html! {
                                                            <Spark data={spark.clone()} color={metric.color.clone()} width={30} height={8} />
                                                        }).unwrap_or_default()
                                                    }
                                                </div>
                                            </div>
                                        })
                                    }
                                </div>
                            }).unwrap_or_default()
                        } else {
                            Html::default()
                        }
                    }
                </div>
                {
                    if props.task.status != "queued" {
                        html! {
                            <div class="dag-node__progress">
                                <div
                                    class="dag-node__progress-fill"
                                    style={format!(
                                        "width:{}%;background:{};",
                                        progress,
                                        if props.task.status == "done" {
                                            status_color.to_string()
                                        } else {
                                            format!("linear-gradient(90deg, {}, {})", alpha(status_color, 0.70), status_color)
                                        }
                                    )}
                                />
                            </div>
                        }
                    } else {
                        Html::default()
                    }
                }
            </div>
        </button>
    }
}
