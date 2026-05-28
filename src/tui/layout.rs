use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub struct GameLayout {
    pub header: Rect,
    pub game_area: Rect,
    pub cards_panel: Rect,
}

impl GameLayout {
    pub fn compute(area: Rect) -> Self {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(3),
                Constraint::Length(3),
            ])
            .split(area);
        GameLayout {
            header: chunks[0],
            game_area: chunks[1],
            cards_panel: chunks[2],
        }
    }
}
