use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::game::state::GameState;

pub fn render(area: Rect, buf: &mut Buffer, state: &GameState) {
    if area.height == 0 || area.width == 0 {
        return;
    }

    // Separator line on top
    let sep: String = "─".repeat(area.width as usize);
    buf.set_string(
        area.x,
        area.y,
        &sep,
        Style::default().fg(Color::Rgb(40, 40, 40)),
    );

    let inner = Rect::new(area.x, area.y + 1, area.width, area.height.saturating_sub(1));
    if inner.height == 0 {
        return;
    }

    if state.cards.held_cards.is_empty() {
        let line = Line::from(vec![Span::styled(
            " no cards yet — pick one to start fighting",
            Style::default().fg(Color::Rgb(80, 80, 80)),
        )]);
        Paragraph::new(line).render(inner, buf);
        return;
    }

    // Build a single horizontal line of card chips, wrapping if needed
    let mut spans: Vec<Span> = Vec::new();
    spans.push(Span::raw(" "));

    for (i, card) in state.cards.held_cards.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        }
        spans.push(Span::styled(
            format!("[{}]", card.category.name()),
            Style::default().fg(card.category.color()),
        ));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            card.name,
            Style::default()
                .fg(card.rarity.color())
                .add_modifier(Modifier::BOLD),
        ));
    }

    let para = Paragraph::new(Line::from(spans)).wrap(ratatui::widgets::Wrap { trim: false });
    para.render(inner, buf);
}
