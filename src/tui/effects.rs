use ratatui::style::Color;

use crate::game::combo::ComboTier;

pub fn rainbow_color(tick: u64) -> Color {
    let colors = [
        Color::Red,
        Color::Rgb(255, 165, 0),
        Color::Yellow,
        Color::Green,
        Color::Cyan,
        Color::Blue,
        Color::Magenta,
    ];
    colors[(tick as usize) % colors.len()]
}

pub fn border_color_for_tier(tier: ComboTier, tick: u64) -> Color {
    match tier {
        ComboTier::Inferno => {
            let colors = [Color::Red, Color::Rgb(255, 165, 0), Color::Yellow];
            colors[(tick as usize / 5) % colors.len()]
        }
        ComboTier::Godlike => rainbow_color(tick),
        _ => Color::DarkGray,
    }
}
