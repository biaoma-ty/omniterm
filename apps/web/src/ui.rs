pub const MUTED: &str = "#7a769a";
pub const DIM: &str = "#44405e";
pub const GHOST: &str = "#2a2744";
pub const CYAN: &str = "#00f0d0";
pub const VIOLET: &str = "#8e78ff";
pub const ORANGE: &str = "#f09840";
pub const ROSE: &str = "#f0607a";
pub const LIME: &str = "#7ae858";
pub const BLUE: &str = "#58a8f8";
pub const GOLD: &str = "#e8c040";
pub const PINK: &str = "#e870c8";

pub fn alpha(hex: &str, opacity: f32) -> String {
    let safe = hex.trim_start_matches('#');
    let normalized = if safe.len() == 3 {
        safe.chars()
            .flat_map(|part| [part, part])
            .collect::<String>()
    } else {
        safe.to_string()
    };

    let red = u8::from_str_radix(&normalized[0..2], 16).unwrap_or(0);
    let green = u8::from_str_radix(&normalized[2..4], 16).unwrap_or(0);
    let blue = u8::from_str_radix(&normalized[4..6], 16).unwrap_or(0);
    format!("rgba({red}, {green}, {blue}, {opacity})")
}

pub fn format_elapsed(total_seconds: u16) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}

pub fn task_status_color(status: &str) -> &'static str {
    match status {
        "done" => CYAN,
        "running" => VIOLET,
        "queued" => GHOST,
        _ => MUTED,
    }
}

pub fn agent_color(agent: &str) -> &'static str {
    match agent {
        "Architect" => GOLD,
        "Frontend" => CYAN,
        "Backend" => VIOLET,
        "Stylist" => PINK,
        "Tester" => LIME,
        "DevOps" => BLUE,
        _ => MUTED,
    }
}

pub fn pipeline_icon(icon: &str) -> &'static str {
    match icon {
        "pkg" => "□",
        "ts" => "⬡",
        "lint" => "✎",
        "test" => "◆",
        "build" => "⚡",
        "visual" => "◉",
        "deploy" => "▲",
        _ => "·",
    }
}
