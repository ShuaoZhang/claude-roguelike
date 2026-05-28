use crate::net;

pub async fn tool(
    name: Option<String>,
    input: Option<String>,
    wait: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let name = name
        .or_else(|| std::env::var("CLAUDE_TOOL_NAME").ok())
        .unwrap_or_else(|| "Unknown".to_string());

    let meta = input.map(|i| net::ToolMeta {
        input: Some(i),
        ..Default::default()
    });

    let event = net::GameEvent::Tool {
        name,
        timestamp: net::timestamp_now(),
        meta,
    };

    net::client::send_event_best_effort(&event);

    // Wait briefly for cards to appear (game processes event then may write cards file)
    if wait > 0 {
        let cards_path = net::cards_file_path();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(wait);
        loop {
            if cards_path.exists() {
                print_pending_cards();
                std::process::exit(2);
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        }
    } else {
        // legacy mode: print if already present
        check_pending_cards();
    }

    Ok(())
}

pub async fn notify(message: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let message = message
        .or_else(|| std::env::var("CLAUDE_NOTIFICATION").ok())
        .unwrap_or_default();

    let event = net::GameEvent::Notify {
        message,
        timestamp: net::timestamp_now(),
    };

    net::client::send_event_best_effort(&event);
    Ok(())
}

pub async fn card_pick(index: usize) -> Result<(), Box<dyn std::error::Error>> {
    let event = net::GameEvent::CardPick {
        index,
        timestamp: net::timestamp_now(),
    };

    net::client::send_event_best_effort(&event);
    println!("Card {} selected.", index + 1);
    Ok(())
}

pub async fn test() -> Result<(), Box<dyn std::error::Error>> {
    let socket_path = net::default_socket_path();

    if !socket_path.exists() {
        println!("No game running (socket not found at {:?})", socket_path);
        return Ok(());
    }

    let event = net::GameEvent::Tool {
        name: "Test".to_string(),
        timestamp: net::timestamp_now(),
        meta: None,
    };

    match net::client::send_event(&socket_path, &event) {
        Ok(_) => println!("Connection OK!"),
        Err(e) => println!("Connection failed: {}", e),
    }

    Ok(())
}

fn check_pending_cards() {
    print_pending_cards();
}

fn print_pending_cards() {
    let cards_path = net::cards_file_path();
    if !cards_path.exists() {
        return;
    }

    let data = match std::fs::read_to_string(&cards_path) {
        Ok(d) => d,
        Err(_) => return,
    };

    let pending: net::PendingCards = match serde_json::from_str(&data) {
        Ok(p) => p,
        Err(_) => return,
    };

    println!("🎴 CLAUDE ROGUELIKE — CARD SELECTION (Wave {})", pending.wave);
    println!("The combat game is offering you 3 upgrade cards. Please ask the user to pick one:");
    for card in &pending.cards {
        println!(
            "  {}. [{}|{}] {} — {}",
            card.index + 1,
            card.rarity,
            card.category,
            card.name,
            card.description
        );
    }
    println!("Use AskUserQuestion (header: \"Card\"), then run:");
    println!("  claude-roguelike event card-pick --index=<0|1|2>");
}
