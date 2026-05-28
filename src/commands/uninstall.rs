use crate::persistence::settings;

const CLAUDE_MD_BEGIN: &str = "<!-- claude-roguelike:begin -->";
const CLAUDE_MD_END: &str = "<!-- claude-roguelike:end -->";

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    println!("Claude Roguelike Uninstall");
    println!();

    let mut s = settings::read_settings()?;
    settings::remove_hooks(&mut s)?;
    settings::write_settings(&s)?;
    println!("  Removing hooks from ~/.claude/settings.json... done");

    // Remove instructions from CLAUDE.md
    remove_claude_md()?;
    println!("  Removing game instructions from ~/.claude/CLAUDE.md... done");

    // Stop any running daemon
    let event = crate::net::GameEvent::Shutdown {
        timestamp: crate::net::timestamp_now(),
    };
    crate::net::client::send_event_best_effort(&event);
    println!("  Stopping any running game daemon... done");
    println!();
    println!("  Everything removed. Your other settings are untouched.");
    println!("  To also remove the binary: npm uninstall -g claude-roguelike");

    Ok(())
}

fn remove_claude_md() -> Result<(), Box<dyn std::error::Error>> {
    let md_path = dirs::home_dir()
        .ok_or("cannot find home directory")?
        .join(".claude")
        .join("CLAUDE.md");

    if !md_path.exists() {
        return Ok(());
    }

    let content = std::fs::read_to_string(&md_path)?;
    if let (Some(start), Some(end)) = (content.find(CLAUDE_MD_BEGIN), content.find(CLAUDE_MD_END)) {
        let before = &content[..start];
        let after = &content[end + CLAUDE_MD_END.len()..];
        let result = format!("{}{}", before.trim_end(), after.trim_start());
        let result = result.trim().to_string();
        if result.is_empty() {
            std::fs::remove_file(&md_path)?;
        } else {
            std::fs::write(&md_path, format!("{}\n", result))?;
        }
    }

    Ok(())
}
