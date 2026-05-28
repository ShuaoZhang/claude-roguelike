use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Widget;

use crate::game::enemies::EnemyType;
use crate::game::state::GameState;

pub fn render(area: Rect, buf: &mut Buffer, state: &GameState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    // subtle dot grid background
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if (x + y) % 4 == 0 {
                buf.set_string(x, y, "·", Style::default().fg(Color::Rgb(30, 30, 30)));
            }
        }
    }

    if state.nuke_frames > 0 {
        render_nuke(area, buf, state.nuke_frames);
        return;
    }

    // Boss HP bar at top of area
    if let Some(boss) = state.enemies.iter().find(|e| e.alive && e.enemy_type == EnemyType::Boss) {
        render_boss_hp(area, buf, boss);
    }

    // Enemies
    for enemy in &state.enemies {
        if !enemy.alive {
            continue;
        }
        let ex = area.x + (enemy.x * 2).min(area.width.saturating_sub(2));
        let ey = area.y + enemy.y.min(area.height.saturating_sub(1));

        if ex + 1 < area.x + area.width && ey < area.y + area.height {
            buf.set_string(ex, ey, enemy.enemy_type.char(), Style::default());

            // HP pip below enemy if not full
            if enemy.hp < enemy.max_hp && ey + 1 < area.y + area.height {
                let pct = enemy.hp as f64 / enemy.max_hp as f64;
                let hp_char = if pct > 0.6 { "▓" } else if pct > 0.3 { "▒" } else { "░" };
                let hp_color = if pct > 0.6 {
                    Color::Green
                } else if pct > 0.3 {
                    Color::Yellow
                } else {
                    Color::Red
                };
                buf.set_string(ex, ey + 1, hp_char, Style::default().fg(hp_color));
            }

            if !enemy.burn_stacks.is_empty() {
                let burn_x = ex + 2;
                if burn_x < area.x + area.width {
                    buf.set_string(
                        burn_x,
                        ey,
                        "~",
                        Style::default().fg(Color::Rgb(255, 100, 0)),
                    );
                }
            }
        }
    }

    // Companions
    for companion in &state.companions {
        let cx = area.x + (companion.x * 2).min(area.width.saturating_sub(2));
        let cy = area.y + companion.y.min(area.height.saturating_sub(1));
        if cx + 1 < area.x + area.width && cy < area.y + area.height {
            buf.set_string(cx, cy, "🐉", Style::default());
        }
    }

    // Effects (damage numbers, explosions)
    for effect in &state.effects {
        let ex = area.x + (effect.x * 2).min(area.width.saturating_sub(2));
        let ey = area.y + effect.y.min(area.height.saturating_sub(1));
        if ex < area.x + area.width && ey < area.y + area.height {
            let style = Style::default()
                .fg(effect.color)
                .add_modifier(Modifier::BOLD);
            let max_chars = (area.x + area.width - ex) as usize;
            let truncated: String = effect.text.chars().take(max_chars).collect();
            buf.set_string(ex, ey, &truncated, style);
        }
    }

    // Wave clear message
    if state.waves.is_wave_clear() && !state.cards.pending_selection && state.waves.current_wave > 0 {
        let msg = "── WAVE CLEAR ──";
        let x = area.x + area.width.saturating_sub(msg.len() as u16) / 2;
        let y = area.y + area.height / 2;
        if y < area.y + area.height {
            buf.set_string(
                x,
                y,
                msg,
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            );
        }
    }

    // Waiting state
    if state.waves.current_wave == 0 && !state.cards.pending_selection {
        let msg = "Waiting...";
        let x = area.x + area.width.saturating_sub(msg.len() as u16) / 2;
        let y = area.y + area.height / 2;
        if y < area.y + area.height {
            buf.set_string(x, y, msg, Style::default().fg(Color::DarkGray));
        }
    }
}

fn render_boss_hp(area: Rect, buf: &mut Buffer, boss: &crate::game::enemies::Enemy) {
    let pct = (boss.hp as f64 / boss.max_hp as f64 * 100.0) as u16;
    let bar_width = area.width.saturating_sub(14);
    let filled = (bar_width as f64 * boss.hp as f64 / boss.max_hp as f64) as u16;

    let label = format!("👑 BOSS {}% ", pct);
    let x = area.x;
    let y = area.y;

    buf.set_string(
        x,
        y,
        &label,
        Style::default()
            .fg(Color::Rgb(255, 215, 0))
            .add_modifier(Modifier::BOLD),
    );

    let bar_x = x + label.chars().count() as u16;
    for i in 0..bar_width.min(area.width.saturating_sub(bar_x - area.x)) {
        let ch = if i < filled { "█" } else { "░" };
        let color = if i < filled {
            Color::Red
        } else {
            Color::Rgb(40, 40, 40)
        };
        buf.set_string(bar_x + i, y, ch, Style::default().fg(color));
    }
}

fn render_nuke(area: Rect, buf: &mut Buffer, frames: u32) {
    let chars = ["█", "▓", "▒", "░", " "];
    let colors = [
        Color::White,
        Color::Yellow,
        Color::Red,
        Color::Rgb(255, 100, 0),
    ];
    let color = colors[(frames as usize) % colors.len()];

    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            let ch = chars[(x as usize + y as usize + frames as usize) % chars.len()];
            buf.set_string(
                x,
                y,
                ch,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            );
        }
    }

    let msg = " ☢ NUCLEAR STRIKE ☢ ";
    let x = area.x + area.width.saturating_sub(msg.len() as u16) / 2;
    let y = area.y + area.height / 2;
    if y < area.y + area.height {
        buf.set_string(
            x,
            y,
            msg,
            Style::default()
                .fg(Color::White)
                .bg(Color::Red)
                .add_modifier(Modifier::BOLD),
        );
    }
}
