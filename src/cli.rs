use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "claude-roguelike", about = "AI-driven terminal combat game for Claude Code")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Configure Claude Code hooks (interactive)
    Setup {
        #[arg(long)]
        silent: bool,
    },
    /// Remove hooks from Claude Code settings
    Uninstall,
    /// Start the game TUI
    Play {
        #[arg(long)]
        session_id: Option<String>,
    },
    /// Start game in side pane (called by SessionStart hook)
    DaemonStart {
        #[arg(long)]
        session_id: Option<String>,
    },
    /// Stop game, show summary (called by Stop hook)
    DaemonStop,
    /// Send game event (called by hooks)
    Event {
        #[command(subcommand)]
        event_type: EventType,
    },
    /// Show lifetime stats and high scores
    Stats,
}

#[derive(Subcommand)]
pub enum EventType {
    /// Tool call event
    Tool {
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        input: Option<String>,
        /// Seconds to wait for a card-selection file to appear after sending the event.
        /// If a card file appears, prints card info to stdout and exits with code 2
        /// so the asyncRewake hook wakes the model.
        #[arg(long, default_value = "0")]
        wait: u64,
    },
    /// Notification event
    Notify {
        #[arg(long)]
        message: Option<String>,
    },
    /// Pick a card (called from Claude Code)
    CardPick {
        #[arg(long)]
        index: usize,
    },
    /// Verify socket connection
    #[command(name = "--test")]
    Test,
}
