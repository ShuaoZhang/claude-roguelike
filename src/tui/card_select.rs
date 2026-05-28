use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget};

use crate::game::cards::CardSystem;

pub fn render(area: Rect, buf: &mut Buffer, cards: &CardSystem) {
    let offering = match &cards.offering {
        Some(o) => o,
        None => return,
    };

    // Center the popup
    let popup_width = area.width.min(40).max(20);
    let popup_height = (3 + offering.len() as u16 * 2 + 1).min(area.height);
    let popup_x = area.x + (area.width.saturating_sub(popup_width)) / 2;
    let popup_y = area.y + (area.height.saturating_sub(popup_height)) / 2;

    let popup_area = Rect::new(popup_x, popup_y, popup_width, popup_height);
    Clear.render(popup_area, buf);

    let title = " 🎴 PICK A CARD ";

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(Color::Rgb(255, 215, 0))
                .add_modifier(Modifier::BOLD),
        );
    let inner = block.inner(popup_area);
    block.render(popup_area, buf);

    let mut lines = Vec::new();

    for (i, card) in offering.iter().enumerate() {
        let rarity_style = Style::default()
            .fg(card.rarity.color())
            .add_modifier(Modifier::BOLD);
        let cat_style = Style::default().fg(card.category.color());

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {}. ", i + 1),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(card.name, rarity_style),
            Span::styled(
                format!(" [{}]", card.category.name()),
                cat_style,
            ),
        ]));

        if (inner.height as usize) > lines.len() + 1 {
            lines.push(Line::from(vec![
                Span::raw("    "),
                Span::styled(card.description, Style::default().fg(Color::Gray)),
            ]));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Waiting for pick in CC...",
        Style::default().fg(Color::Rgb(80, 80, 80)),
    )));

    let para = Paragraph::new(lines);
    para.render(inner, buf);
}
