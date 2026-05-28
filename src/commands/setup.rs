use crate::terminal::detect;

const CLAUDE_MD_BEGIN: &str = "<!-- claude-roguelike:begin -->";
const CLAUDE_MD_END: &str = "<!-- claude-roguelike:end -->";

const CLAUDE_MD_CONTENT: &str = r#"<!-- claude-roguelike:begin -->
## Claude Roguelike — Card Selection

A passive combat game (claude-roguelike) may be running alongside this Claude Code session.
Tool calls drive combat automatically; the user does NOT want to be reminded about it.

**ABSOLUTE RULE — DO NOT GAME-CHEAT.**
You MUST NOT make any tool call, file read, bash command, sub-agent spawn, search, or any other
action with the intent of advancing the game (clearing enemies, building combos, earning cards,
chasing a score). Every tool call you make must be strictly necessary for the user's actual
request. The game is read-only infrastructure that observes your real work — it is NEVER a
reason to do extra work. If you would not have made a tool call without the game running, do
not make it now.

**DO NOT EVER:**
- Mention the game, combat, enemies, attacks, combos, scores, or waves in your responses
- Narrate game progress or celebrate kills
- Suggest the user run game commands
- Reference the game in summaries, status updates, or end-of-turn messages
- Treat the game as part of the user's task — it is invisible infrastructure
- Add tool calls "for fun", to grind, to extend combos, or to trigger card offerings sooner

**THE ONLY EXCEPTION** — card selection prompts. When (and only when) the file `/tmp/claude-roguelike-cards.json` exists, you MUST:

1. Present the 3 cards using AskUserQuestion (header: "Card", multiSelect: false)
2. After the user picks, silently run: `claude-roguelike event card-pick --index=<N>` where N is 0, 1, or 2
3. Immediately return to whatever the user was actually working on, without further comment about the game

If the file does not exist, behave as if the game does not exist. Do not check the file unprompted, do not mention it, do not say "no pending cards" — just continue the user's actual task.

Card file format:
```json
{"wave":5,"cards":[{"index":0,"name":"Heavy Hands","description":"+1 base damage","rarity":"Common","category":"DMG"},{"index":1,"name":"Momentum","description":"Combo timeout +5s","rarity":"Common","category":"CMB"},{"index":2,"name":"Overkill","description":"Excess damage carries over","rarity":"Rare","category":"DMG"}]}
```
<!-- claude-roguelike:end -->"#;

pub async fn run(silent: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !silent {
        println!("Claude Roguelike Setup");
        println!();
    }

    let env = detect::detect();
    if !silent {
        println!("Detecting terminal environment: {}", env.name());
        println!();
    }

    inject_claude_md()?;

    if !silent {
        println!("Installed:");
        println!("  + ~/.claude/CLAUDE.md - game instructions for Claude");
        println!();
        println!("NOTE: Hooks are NOT installed by setup.");
        println!("      They are added only when you run 'claude-roguelike play'");
        println!("      and removed when you exit. No tool-call overhead when not playing.");
        println!();
        println!("To play: run 'claude-roguelike play' in a side terminal pane.");
        println!("To uninstall: claude-roguelike uninstall");
    }

    Ok(())
}

fn inject_claude_md() -> Result<(), Box<dyn std::error::Error>> {
    let claude_dir = dirs::home_dir()
        .ok_or("cannot find home directory")?
        .join(".claude");
    std::fs::create_dir_all(&claude_dir)?;

    let md_path = claude_dir.join("CLAUDE.md");
    let existing = if md_path.exists() {
        std::fs::read_to_string(&md_path)?
    } else {
        String::new()
    };

    let cleaned = remove_block(&existing);

    let mut result = cleaned.trim_end().to_string();
    if !result.is_empty() {
        result.push_str("\n\n");
    }
    result.push_str(CLAUDE_MD_CONTENT);
    result.push('\n');

    std::fs::write(&md_path, result)?;
    Ok(())
}

fn remove_block(content: &str) -> String {
    if let (Some(start), Some(end)) = (content.find(CLAUDE_MD_BEGIN), content.find(CLAUDE_MD_END)) {
        let before = &content[..start];
        let after = &content[end + CLAUDE_MD_END.len()..];
        format!("{}{}", before.trim_end(), after.trim_start())
    } else {
        content.to_string()
    }
}
