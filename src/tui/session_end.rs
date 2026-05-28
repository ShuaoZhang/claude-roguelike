use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget};

use crate::game::state::GameState;

pub fn render(area: Rect, buf: &mut Buffer, state: &GameState) {
    Clear.render(area, buf);

    let popup_width = area.width.min(36).max(20);
    let popup_height = area.height.min(18).max(8);
    let popup_x = area.x + (area.width.saturating_sub(popup_width)) / 2;
    let popup_y = area.y + (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(popup_x, popup_y, popup_width, popup_height);

    let block = Block::default()
        .title(" GG ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(Color::Rgb(255, 215, 0))
                .add_modifier(Modifier::BOLD),
        );
    let inner = block.inner(popup_area);
    block.render(popup_area, buf);

    let score = state.score.total_score.to_string();
    let waves = state.waves.total_waves_cleared.to_string();
    let enemies = state.total_kills.to_string();
    let combo = state.combo.best_combo.to_string();
    let tools = state.total_tool_calls.to_string();
    let duration = state.format_duration();

    let mut lines: Vec<Line<'_>> = Vec::new();
    lines.push(Line::from(""));
    lines.push(stat_line("Score", &score));
    lines.push(stat_line("Waves", &waves));
    lines.push(stat_line("Kills", &enemies));
    lines.push(stat_line("Combo", &combo));
    lines.push(stat_line("Tools", &tools));
    lines.push(stat_line("Time", &duration));
    lines.push(Line::from(""));

    if let Some(ref moment) = state.best_moment {
        lines.push(Line::from(vec![
            Span::styled(" ★ ", Style::default().fg(Color::Yellow)),
            Span::styled(moment.as_str(), Style::default().fg(Color::White)),
        ]));
    }

    if !state.cards.held_cards.is_empty() {
        lines.push(Line::from(""));
        let card_names: Vec<&str> = state.cards.held_cards.iter().map(|c| c.name).collect();
        lines.push(Line::from(Span::styled(
            format!(" {} ", card_names.join(" · ")),
            Style::default().fg(Color::Rgb(120, 120, 120)),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "press q to close",
        Style::default().fg(Color::Rgb(60, 60, 60)),
    )));

    let para = Paragraph::new(lines).alignment(Alignment::Left);
    para.render(inner, buf);
}

fn stat_line<'a>(label: &'a str, value: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("  {:<8}", label),
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ),
        Span::styled(
            value.to_string(),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
    ])
}
