use yew::prelude::*;

use crate::ui::alpha;

#[derive(Properties, PartialEq)]
pub struct DotProps {
    pub color: String,
    #[prop_or(5)]
    pub size: u16,
    #[prop_or(false)]
    pub pulse: bool,
    #[prop_or(false)]
    pub glow: bool,
}

#[function_component(Dot)]
pub fn dot(props: &DotProps) -> Html {
    let glow = if props.glow {
        format!("box-shadow: 0 0 {}px {};", props.size * 2, alpha(&props.color, 0.55))
    } else {
        String::new()
    };
    let animation = if props.pulse {
        "animation: pulse 2s ease-in-out infinite;"
    } else {
        ""
    };
    let style = format!(
        "width:{}px;height:{}px;background:{};{}{}",
        props.size, props.size, props.color, glow, animation
    );
    html! { <span class={classes!("ui-dot", props.pulse.then_some("is-pulse"))} style={style} /> }
}

#[derive(Properties, PartialEq)]
pub struct BadgeProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_else(|| "#7a769a".to_string())]
    pub color: String,
    #[prop_or_default]
    pub icon: Option<AttrValue>,
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    #[prop_or(false)]
    pub active: bool,
    #[prop_or(false)]
    pub glow: bool,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(Badge)]
pub fn badge(props: &BadgeProps) -> Html {
    let background = alpha(&props.color, if props.active { 0.16 } else { 0.08 });
    let border_color = alpha(&props.color, if props.active { 0.30 } else { 0.16 });
    let shadow = if props.glow {
        format!("box-shadow: 0 0 10px {};", alpha(&props.color, 0.18))
    } else {
        String::new()
    };
    let style = format!("color:{};background:{};border-color:{};{}", props.color, background, border_color, shadow);
    let onclick = props.onclick.clone().unwrap_or_default();

    html! {
        <span
            class={classes!("ui-badge", props.onclick.is_some().then_some("is-clickable"), props.class.clone())}
            style={style}
            onclick={onclick}
        >
            {
                props.icon.as_ref().map(|icon| html! { <span class="ui-badge__icon">{icon.clone()}</span> }).unwrap_or_default()
            }
            { for props.children.iter() }
        </span>
    }
}

#[derive(Properties, PartialEq)]
pub struct RingProps {
    pub value: u16,
    #[prop_or(28)]
    pub size: u16,
    #[prop_or(2.5)]
    pub stroke_width: f32,
    pub color: String,
}

#[function_component(Ring)]
pub fn ring(props: &RingProps) -> Html {
    let radius = (props.size as f32 - props.stroke_width) / 2.0;
    let circumference = 2.0 * std::f32::consts::PI * radius;
    let dash_offset = circumference - (props.value as f32 / 100.0) * circumference;

    html! {
        <svg
            width={props.size.to_string()}
            height={props.size.to_string()}
            class="ui-ring"
            style="transform: rotate(-90deg); flex-shrink: 0;"
        >
            <circle
                cx={(props.size / 2).to_string()}
                cy={(props.size / 2).to_string()}
                r={radius.to_string()}
                fill="none"
                stroke={alpha(&props.color, 0.12)}
                stroke-width={props.stroke_width.to_string()}
            />
            <circle
                cx={(props.size / 2).to_string()}
                cy={(props.size / 2).to_string()}
                r={radius.to_string()}
                fill="none"
                stroke={props.color.clone()}
                stroke-width={props.stroke_width.to_string()}
                stroke-dasharray={circumference.to_string()}
                stroke-dashoffset={dash_offset.to_string()}
                stroke-linecap="round"
            />
        </svg>
    }
}

#[derive(Properties, PartialEq)]
pub struct SparkProps {
    pub data: Vec<u16>,
    pub color: String,
    #[prop_or(50)]
    pub width: u16,
    #[prop_or(14)]
    pub height: u16,
}

#[function_component(Spark)]
pub fn spark(props: &SparkProps) -> Html {
    let max = props.data.iter().copied().max().unwrap_or(1) as f32;
    let min = props.data.iter().copied().min().unwrap_or(0) as f32;
    let range = (max - min).max(1.0);
    let points = props
        .data
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = if props.data.len() > 1 {
                index as f32 / (props.data.len() - 1) as f32 * props.width as f32
            } else {
                0.0
            };
            let y = props.height as f32 - ((*value as f32 - min) / range) * props.height as f32;
            format!("{x},{y}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let gid = format!(
        "sp-{}-{}-{}",
        props.color.replace('#', ""),
        props.width,
        props.height
    );

    html! {
        <svg width={props.width.to_string()} height={props.height.to_string()} class="ui-spark">
            <defs>
                <linearGradient id={gid.clone()} x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color={props.color.clone()} stop-opacity="0.25" />
                    <stop offset="100%" stop-color={props.color.clone()} stop-opacity="0" />
                </linearGradient>
            </defs>
            <polygon
                points={format!("0,{} {} {},{}", props.height, points, props.width, props.height)}
                fill={format!("url(#{gid})")}
            />
            <polyline
                points={points}
                fill="none"
                stroke={props.color.clone()}
                stroke-width="1.2"
                stroke-linecap="round"
            />
        </svg>
    }
}
