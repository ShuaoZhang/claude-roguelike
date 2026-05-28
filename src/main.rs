mod cli;
mod commands;
mod game;
mod net;
mod persistence;
mod terminal;
mod tui;

use clap::Parser;
use cli::{Cli, Command, EventType};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Setup { silent } => commands::setup::run(silent).await,
        Command::Uninstall => commands::uninstall::run().await,
        Command::Play { session_id } => commands::play::run(session_id).await,
        Command::DaemonStart { session_id } => commands::daemon::start(session_id).await,
        Command::DaemonStop => commands::daemon::stop().await,
        Command::Event { event_type } => match event_type {
            EventType::Tool { name, input, wait } => commands::event::tool(name, input, wait).await,
            EventType::Notify { message } => commands::event::notify(message).await,
            EventType::CardPick { index } => commands::event::card_pick(index).await,
            EventType::Test => commands::event::test().await,
        },
        Command::Stats => commands::stats::run().await,
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
