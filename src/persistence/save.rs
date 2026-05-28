use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SaveData {
    pub version: u32,
    pub total_sessions: u32,
    pub total_tool_calls: u64,
    pub total_enemies_killed: u64,
    pub total_score: u64,
    pub total_tokens_consumed: u64,
    pub total_combos_broken: u64,
    pub highest_combo: u32,
    pub high_scores: Vec<SessionRecord>,
    pub unlocked_cards: HashSet<String>,
    pub seen_cards: HashSet<String>,
    pub daily_scores: HashMap<String, u64>,
    pub daily_streak: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionRecord {
    pub date: String,
    pub score: u64,
    pub max_combo: u32,
    pub waves_cleared: u32,
    pub enemies_killed: u32,
    pub tool_calls: u32,
    pub duration_seconds: u32,
    pub cards_held: Vec<String>,
    pub best_moment: String,
}

impl SaveData {
    pub fn save_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".claude-roguelike")
    }

    pub fn save_path() -> PathBuf {
        Self::save_dir().join("save.json")
    }

    pub fn load() -> Self {
        let path = Self::save_path();
        if path.exists() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                if let Ok(save) = serde_json::from_str(&data) {
                    return save;
                }
            }
        }
        Self {
            version: 1,
            ..Default::default()
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let dir = Self::save_dir();
        std::fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(Self::save_path(), json)?;
        Ok(())
    }

    pub fn record_session(&mut self, record: SessionRecord) {
        self.total_sessions += 1;
        self.total_score += record.score;
        self.total_tool_calls += record.tool_calls as u64;
        self.total_enemies_killed += record.enemies_killed as u64;

        if record.max_combo > self.highest_combo {
            self.highest_combo = record.max_combo;
        }

        let today = record.date.clone();
        let current_best = self.daily_scores.get(&today).copied().unwrap_or(0);
        if record.score > current_best {
            self.daily_scores.insert(today, record.score);
        }

        self.high_scores.push(record);
        self.high_scores.sort_by(|a, b| b.score.cmp(&a.score));
        self.high_scores.truncate(10);
    }
}
