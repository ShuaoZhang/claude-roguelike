use rand::seq::SliceRandom;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardCategory {
    Attack,      // unlocks a tool attack
    Damage,      // boosts damage
    Combo,       // combo mechanics
    Token,       // CC-token-themed
    Agent,       // CC-agent-themed
    Meta,        // misc / score
}

impl CardCategory {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Attack => "ATK",
            Self::Damage => "DMG",
            Self::Combo => "CMB",
            Self::Token => "TKN",
            Self::Agent => "AGT",
            Self::Meta => "META",
        }
    }

    pub fn color(&self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            Self::Attack => Color::Rgb(255, 100, 100),
            Self::Damage => Color::Red,
            Self::Combo => Color::Yellow,
            Self::Token => Color::Rgb(255, 165, 0),
            Self::Agent => Color::Magenta,
            Self::Meta => Color::Green,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

impl Rarity {
    pub fn color(&self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            Self::Common => Color::White,
            Self::Uncommon => Color::Green,
            Self::Rare => Color::Blue,
            Self::Legendary => Color::Rgb(255, 215, 0),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Rare => "Rare",
            Self::Legendary => "Legendary",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Card {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: CardCategory,
    pub rarity: Rarity,
}

pub fn attack_unlock_cards() -> Vec<Card> {
    vec![
        Card {
            id: "atk_read",
            name: "Scout's Eye",
            description: "Read tool deals 1 damage per call",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
        Card {
            id: "atk_edit",
            name: "Precision Edit",
            description: "Edit tool deals 3 damage per call",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
        Card {
            id: "atk_write",
            name: "Creator's Hammer",
            description: "Write tool deals 5 damage per call",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
        Card {
            id: "atk_bash",
            name: "Shell Lightning",
            description: "Bash tool deals 2 damage per call (10 if test/build passes)",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
        Card {
            id: "atk_grep",
            name: "Pattern Pulse",
            description: "Grep/Glob deal 1 damage per call",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
        Card {
            id: "atk_agent",
            name: "Summoner",
            description: "Agent spawns a companion that attacks 2 dmg/event",
            category: CardCategory::Attack,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "atk_web",
            name: "Meteor Caller",
            description: "WebFetch/WebSearch deals 8 damage per call",
            category: CardCategory::Attack,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "atk_autotick",
            name: "Idle Hands",
            description: "Auto-attack 1 dmg every 2 seconds",
            category: CardCategory::Attack,
            rarity: Rarity::Common,
        },
    ]
}

pub fn upgrade_cards() -> Vec<Card> {
    vec![
        // === Damage upgrades ===
        Card {
            id: "heavy_hands",
            name: "Heavy Hands",
            description: "+1 base damage to all attacks",
            category: CardCategory::Damage,
            rarity: Rarity::Common,
        },
        Card {
            id: "critical_eye",
            name: "Critical Eye",
            description: "15% chance for 3x damage",
            category: CardCategory::Damage,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "overkill",
            name: "Overkill",
            description: "Excess damage carries to next enemy",
            category: CardCategory::Damage,
            rarity: Rarity::Rare,
        },
        Card {
            id: "burn",
            name: "Burn",
            description: "Attacks apply 1 dmg/s for 3s",
            category: CardCategory::Damage,
            rarity: Rarity::Common,
        },
        Card {
            id: "architect",
            name: "Architect",
            description: "Edit attacks deal double damage",
            category: CardCategory::Damage,
            rarity: Rarity::Common,
        },
        Card {
            id: "speed_reader",
            name: "Speed Reader",
            description: "Read attacks hit all enemies",
            category: CardCategory::Damage,
            rarity: Rarity::Common,
        },
        Card {
            id: "greenfield",
            name: "Greenfield",
            description: "Write damage +5",
            category: CardCategory::Damage,
            rarity: Rarity::Common,
        },
        Card {
            id: "grep_storm",
            name: "Grep Storm",
            description: "Grep/Glob hit all enemies",
            category: CardCategory::Damage,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "refactor_streak",
            name: "Refactor Streak",
            description: "3rd consecutive Edit deals 4x damage",
            category: CardCategory::Damage,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "tdd_master",
            name: "TDD Master",
            description: "Edit then Bash(test) = 2x damage on test",
            category: CardCategory::Damage,
            rarity: Rarity::Rare,
        },
        Card {
            id: "build_cannon",
            name: "Build Cannon",
            description: "Build pass damage +20",
            category: CardCategory::Damage,
            rarity: Rarity::Rare,
        },

        // === Combo ===
        Card {
            id: "momentum",
            name: "Momentum",
            description: "Combo timeout 10s -> 15s",
            category: CardCategory::Combo,
            rarity: Rarity::Common,
        },
        Card {
            id: "unbreakable",
            name: "Unbreakable",
            description: "First combo pause per wave doesn't break",
            category: CardCategory::Combo,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "chain_lightning",
            name: "Chain Lightning",
            description: "At combo 20+, hits 1 adjacent enemy",
            category: CardCategory::Combo,
            rarity: Rarity::Rare,
        },
        Card {
            id: "aftershock",
            name: "Aftershock",
            description: "Combo break at 15+ deals AOE",
            category: CardCategory::Combo,
            rarity: Rarity::Uncommon,
        },

        // === Token-themed ===
        Card {
            id: "token_surge",
            name: "Token Surge",
            description: "Every 1k tokens consumed = +1 base damage",
            category: CardCategory::Token,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "context_burn",
            name: "Context Burn",
            description: "Every 5k tokens = AOE damage = combo count",
            category: CardCategory::Token,
            rarity: Rarity::Rare,
        },
        Card {
            id: "prompt_cache",
            name: "Prompt Cache",
            description: "First 10 attacks of session +5 damage",
            category: CardCategory::Token,
            rarity: Rarity::Common,
        },
        Card {
            id: "thinking_overhead",
            name: "Thinking Overhead",
            description: "Each Notify event = 5 burn damage",
            category: CardCategory::Token,
            rarity: Rarity::Common,
        },
        Card {
            id: "compactor",
            name: "Compactor",
            description: "Every 20k tokens triggers a nuke",
            category: CardCategory::Token,
            rarity: Rarity::Legendary,
        },

        // === Agent-themed ===
        Card {
            id: "hive_mind",
            name: "Hive Mind",
            description: "Each Agent spawn = permanent +1 base damage",
            category: CardCategory::Agent,
            rarity: Rarity::Rare,
        },
        Card {
            id: "subagent_storm",
            name: "Subagent Storm",
            description: "Agent spawn deals 20 AOE damage",
            category: CardCategory::Agent,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "swarm",
            name: "Swarm",
            description: "Each companion attacks 3 enemies per event",
            category: CardCategory::Agent,
            rarity: Rarity::Rare,
        },
        Card {
            id: "recursive_strike",
            name: "Recursive Strike",
            description: "Agent calls within combo deal damage = combo×3",
            category: CardCategory::Agent,
            rarity: Rarity::Legendary,
        },

        // === Meta ===
        Card {
            id: "gold_rush",
            name: "Gold Rush",
            description: "+50% score multiplier",
            category: CardCategory::Meta,
            rarity: Rarity::Common,
        },
        Card {
            id: "necromancer",
            name: "Necromancer",
            description: "10% chance killed enemies fight for you",
            category: CardCategory::Meta,
            rarity: Rarity::Legendary,
        },
        Card {
            id: "marathon",
            name: "Marathon",
            description: "After 50 tool calls, +2 base damage permanently",
            category: CardCategory::Meta,
            rarity: Rarity::Uncommon,
        },
        Card {
            id: "session_veteran",
            name: "Session Veteran",
            description: "+1 base damage per 10 min elapsed",
            category: CardCategory::Meta,
            rarity: Rarity::Uncommon,
        },
    ]
}

pub struct CardSystem {
    pub held_cards: Vec<Card>,
    pub offering: Option<Vec<Card>>,
    pub pending_selection: bool,
    pub first_pick_done: bool,
}

impl CardSystem {
    pub fn new() -> Self {
        Self {
            held_cards: Vec::new(),
            offering: None,
            pending_selection: false,
            first_pick_done: false,
        }
    }

    /// First offering: only attack-unlock cards.
    /// Later offerings: mostly upgrades + occasionally more attack unlocks.
    pub fn generate_offering(&mut self, force_legendary: bool) {
        let mut rng = rand::thread_rng();
        let mut choices = Vec::new();

        if !self.first_pick_done {
            // First pick: 3 random attack unlocks
            let pool = attack_unlock_cards();
            let mut shuffled = pool;
            shuffled.shuffle(&mut rng);
            choices.extend(shuffled.into_iter().take(3));
        } else {
            // Later picks: upgrades + chance of more attacks
            let mut pool = upgrade_cards();
            // 30% chance per slot to offer an attack-unlock the player doesn't have
            let attacks: Vec<Card> = attack_unlock_cards()
                .into_iter()
                .filter(|c| !self.held_cards.iter().any(|h| h.id == c.id))
                .collect();

            for _ in 0..3 {
                let want_attack = !attacks.is_empty() && rng.gen_bool(0.3);
                if want_attack {
                    let available: Vec<&Card> = attacks
                        .iter()
                        .filter(|c| !choices.iter().any(|ch: &Card| ch.id == c.id))
                        .collect();
                    if let Some(card) = available.choose(&mut rng) {
                        choices.push((*card).clone());
                        continue;
                    }
                }

                let rarity = if force_legendary {
                    Rarity::Legendary
                } else {
                    let roll: f64 = rng.gen();
                    if roll < 0.05 {
                        Rarity::Legendary
                    } else if roll < 0.18 {
                        Rarity::Rare
                    } else if roll < 0.45 {
                        Rarity::Uncommon
                    } else {
                        Rarity::Common
                    }
                };

                pool.shuffle(&mut rng);
                let candidate = pool
                    .iter()
                    .find(|c| {
                        c.rarity == rarity
                            && !choices.iter().any(|ch: &Card| ch.id == c.id)
                            && !self.held_cards.iter().any(|h| h.id == c.id)
                    })
                    .or_else(|| {
                        pool.iter().find(|c| {
                            !choices.iter().any(|ch: &Card| ch.id == c.id)
                                && !self.held_cards.iter().any(|h| h.id == c.id)
                        })
                    });
                if let Some(card) = candidate {
                    choices.push(card.clone());
                }
            }
        }

        self.offering = Some(choices);
        self.pending_selection = true;
    }

    pub fn select_card(&mut self, index: usize) {
        if let Some(ref offering) = self.offering {
            if index < offering.len() {
                self.held_cards.push(offering[index].clone());
            }
        }
        self.offering = None;
        self.pending_selection = false;
        self.first_pick_done = true;
        let _ = std::fs::remove_file(crate::net::cards_file_path());
    }

    pub fn has_card(&self, id: &str) -> bool {
        self.held_cards.iter().any(|c| c.id == id)
    }

    pub fn count_category(&self, cat: CardCategory) -> usize {
        self.held_cards.iter().filter(|c| c.category == cat).count()
    }

    pub fn has_overkill(&self) -> bool {
        self.has_card("overkill")
    }

    pub fn has_burn(&self) -> bool {
        self.has_card("burn")
    }

    pub fn score_multiplier(&self) -> f64 {
        let mut mult = 1.0;
        if self.has_card("gold_rush") {
            mult *= 1.5;
        }
        mult
    }

    pub fn combo_timeout_bonus(&self) -> u64 {
        if self.has_card("momentum") {
            5
        } else {
            0
        }
    }

    pub fn crit_chance(&self) -> f64 {
        if self.has_card("critical_eye") {
            0.15
        } else {
            0.0
        }
    }

    pub fn bonus_damage(
        &self,
        tokens_consumed: u64,
        agents_spawned: u32,
        total_tool_calls: u64,
        attacks_made: u32,
        session_secs: u64,
    ) -> i32 {
        let mut bonus = 0;
        if self.has_card("heavy_hands") {
            bonus += 1;
        }
        if self.has_card("token_surge") {
            bonus += (tokens_consumed / 1000) as i32;
        }
        if self.has_card("hive_mind") {
            bonus += agents_spawned as i32;
        }
        if self.has_card("marathon") && total_tool_calls >= 50 {
            bonus += 2;
        }
        if self.has_card("prompt_cache") && attacks_made < 10 {
            bonus += 5;
        }
        if self.has_card("session_veteran") {
            bonus += (session_secs / 600) as i32;
        }
        bonus
    }

    /// Returns base damage for a tool, or None if not unlocked.
    pub fn tool_unlocked(&self, tool: &str) -> bool {
        match tool {
            "Read" => self.has_card("atk_read"),
            "Edit" => self.has_card("atk_edit"),
            "Write" => self.has_card("atk_write"),
            "Bash" => self.has_card("atk_bash"),
            "Grep" | "Glob" => self.has_card("atk_grep"),
            "Agent" => self.has_card("atk_agent"),
            "WebFetch" | "WebSearch" => self.has_card("atk_web"),
            _ => false,
        }
    }

    pub fn autotick_enabled(&self) -> bool {
        self.has_card("atk_autotick")
    }
}
