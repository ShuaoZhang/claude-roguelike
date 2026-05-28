use crate::net;
use crate::terminal::detect;

pub async fn start(session_id: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let session_id = session_id
        .or_else(|| std::env::var("CLAUDE_SESSION_ID").ok())
        .unwrap_or_else(|| format!("{}", std::process::id()));

    let env = detect::detect();
    let play_cmd = format!("claude-roguelike play --session-id={}", session_id);

    match detect::open_side_pane(&env, &play_cmd) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Could not open side pane ({}): {}", env.name(), e);
            eprintln!("Run '{}' manually in a side terminal.", play_cmd);
        }
    }

    Ok(())
}

pub async fn stop() -> Result<(), Box<dyn std::error::Error>> {
    let event = net::GameEvent::Shutdown {
        timestamp: net::timestamp_now(),
    };
    net::client::send_event_best_effort(&event);
    Ok(())
}
