pub mod client;
pub mod server;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GameEvent {
    #[serde(rename = "tool")]
    Tool {
        name: String,
        timestamp: u64,
        #[serde(default)]
        meta: Option<ToolMeta>,
    },
    #[serde(rename = "notify")]
    Notify {
        message: String,
        timestamp: u64,
    },
    #[serde(rename = "card_pick")]
    CardPick {
        index: usize,
        timestamp: u64,
    },
    #[serde(rename = "shutdown")]
    Shutdown {
        timestamp: u64,
    },
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ToolMeta {
    pub exit_code: Option<i32>,
    pub is_test: Option<bool>,
    pub input: Option<String>,
}

pub fn socket_path(_session_id: &str) -> std::path::PathBuf {
    std::path::PathBuf::from("/tmp/claude-roguelike.sock")
}

pub fn default_socket_path() -> std::path::PathBuf {
    std::path::PathBuf::from("/tmp/claude-roguelike.sock")
}

pub fn timestamp_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn cards_file_path() -> std::path::PathBuf {
    std::path::PathBuf::from("/tmp/claude-roguelike-cards.json")
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PendingCards {
    pub wave: u32,
    pub cards: Vec<CardOffer>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CardOffer {
    pub index: usize,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub category: String,
}
