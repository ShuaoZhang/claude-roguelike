use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use tokio::sync::mpsc;

use crate::game::state::GameState;
use crate::net::GameEvent;
use crate::tui::layout::GameLayout;

pub async fn run_game_loop(
    mut event_rx: mpsc::UnboundedReceiver<GameEvent>,
) -> Result<GameState, Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let size = terminal.size()?;
    let mut state = GameState::new(size.width / 2, size.height.saturating_sub(8));
    let mut dirty = true;

    loop {
        if dirty {
            terminal.draw(|f| {
                let area = f.area();
                let layout = GameLayout::compute(area);

                let new_w = (layout.game_area.width / 2).max(4);
                let new_h = layout.game_area.height.max(3);
                if new_w != state.game_area_width || new_h != state.game_area_height {
                    state.resize(new_w, new_h);
                }

                if state.session_ended {
                    super::session_end::render(area, f.buffer_mut(), &state);
                    return;
                }

                super::header::render(layout.header, f.buffer_mut(), &state);
                super::game_area::render(layout.game_area, f.buffer_mut(), &state);
                super::cards_panel::render(layout.cards_panel, f.buffer_mut(), &state);

                if state.cards.pending_selection {
                    super::card_select::render(layout.game_area, f.buffer_mut(), &state.cards);
                }
            })?;
            dirty = false;
        }

        // Periodic tick — prune expired effects, drive autotick.
        if state.periodic_tick() {
            dirty = true;
        }

        // Poll for keyboard events (non-blocking, short timeout)
        if event::poll(Duration::from_millis(200))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            if state.session_ended {
                                break;
                            }
                            state.end_session();
                            dirty = true;
                        }
                        KeyCode::Char('1') if state.cards.pending_selection => {
                            state.pick_card_external(0);
                            dirty = true;
                        }
                        KeyCode::Char('2') if state.cards.pending_selection => {
                            state.pick_card_external(1);
                            dirty = true;
                        }
                        KeyCode::Char('3') if state.cards.pending_selection => {
                            state.pick_card_external(2);
                            dirty = true;
                        }
                        _ => {}
                    }
                }
                Event::Resize(_, _) => {
                    dirty = true;
                }
                _ => {}
            }
        }

        // Process socket events
        while let Ok(game_event) = event_rx.try_recv() {
            dirty = true;
            match game_event {
                GameEvent::Tool { name, meta, .. } => {
                    let input = meta.as_ref().and_then(|m| m.input.as_deref());
                    state.process_tool_event(&name, input);
                }
                GameEvent::CardPick { index, .. } => {
                    state.pick_card_external(index);
                }
                GameEvent::Notify { message, .. } => {
                    state.process_notify(&message);
                }
                GameEvent::Shutdown { .. } => {
                    state.end_session();
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    Ok(state)
}
