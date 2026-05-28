use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::game::enemies::EnemyType;
use crate::game::state::GameState;

pub fn render(area: Rect, buf: &mut Buffer, state: &GameState) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let wave_str = if state.waves.current_wave == 0 {
        " -- ".to_string()
    } else {
        format!(" W{} ", state.waves.current_wave)
    };

    let boss_alive = state
        .enemies
        .iter()
        .any(|e| e.alive && e.enemy_type == EnemyType::Boss);

    let wave_style = if boss_alive {
        Style::default()
            .fg(Color::Rgb(255, 215, 0))
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    };

    let alive_count = state.enemies.iter().filter(|e| e.alive).count();

    let mut spans = vec![
        Span::styled(wave_str, wave_style),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(" {} killed ", state.total_kills),
            Style::default().fg(Color::Red),
        ),
        Span::styled("│", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(" {} ", format_score(state.score.total_score)),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    ];

    if alive_count > 0 {
        spans.push(Span::styled("│", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(
            format!(" {} left ", alive_count),
            Style::default().fg(Color::Green),
        ));
    }

    let cards_held = state.cards.held_cards.len();
    if cards_held > 0 {
        spans.push(Span::styled("│", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(
            format!(" {}cards ", cards_held),
            Style::default().fg(Color::Magenta),
        ));
    }

    let line = Line::from(spans);
    let para = Paragraph::new(line).alignment(Alignment::Left);
    para.render(area, buf);

    let time_str = format!(" {} ", state.format_duration());
    let time_x = area.x + area.width.saturating_sub(time_str.len() as u16);
    buf.set_string(
        time_x,
        area.y,
        &time_str,
        Style::default().fg(Color::DarkGray),
    );
}

fn format_score(score: u64) -> String {
    if score >= 1_000_000 {
        format!("{:.1}M", score as f64 / 1_000_000.0)
    } else if score >= 1_000 {
        format!("{:.1}k", score as f64 / 1_000.0)
    } else {
        score.to_string()
    }
}
