use tokio::sync::mpsc;

use crate::net;
use crate::net::server::EventServer;
use crate::persistence::{save::{SaveData, SessionRecord}, settings};
use crate::tui::app;

pub async fn run(session_id: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let session_id = session_id
        .or_else(|| std::env::var("CLAUDE_SESSION_ID").ok())
        .unwrap_or_else(|| format!("{}", std::process::id()));

    // Install hooks for the duration of this game session
    install_hooks_temporarily()?;
    let _hook_guard = HookGuard;

    let socket_path = net::socket_path(&session_id);

    let (tx, rx) = mpsc::unbounded_channel();

    let server = EventServer::new(socket_path.clone());
    let server_tx = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = server.listen(server_tx).await {
            eprintln!("Socket server error: {}", e);
        }
    });

    let state = app::run_game_loop(rx).await?;

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let record = SessionRecord {
        date: today,
        score: state.score.total_score,
        max_combo: state.combo.best_combo,
        waves_cleared: state.waves.total_waves_cleared,
        enemies_killed: state.total_kills as u32,
        tool_calls: state.total_tool_calls as u32,
        duration_seconds: state.session_duration_secs() as u32,
        cards_held: state.cards.held_cards.iter().map(|c| c.name.to_string()).collect(),
        best_moment: state.best_moment.unwrap_or_else(|| "N/A".to_string()),
    };

    let mut save = SaveData::load();
    save.record_session(record);
    let _ = save.save();

    let _ = std::fs::remove_file(&socket_path);

    Ok(())
}

fn install_hooks_temporarily() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = settings::read_settings()?;
    settings::add_hooks(&mut s)?;
    settings::write_settings(&s)?;
    Ok(())
}

fn remove_hooks_now() {
    if let Ok(mut s) = settings::read_settings() {
        if settings::remove_hooks(&mut s).is_ok() {
            let _ = settings::write_settings(&s);
        }
    }
}

/// RAII guard so hooks are removed even on panic / Ctrl-C.
struct HookGuard;

impl Drop for HookGuard {
    fn drop(&mut self) {
        remove_hooks_now();
    }
}
