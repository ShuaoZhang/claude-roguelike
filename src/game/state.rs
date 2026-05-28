use std::time::Instant;

use super::cards::CardSystem;
use super::combat::{self, AttackType};
use super::combo::ComboSystem;
use super::enemies::{Enemy, EnemyType};
use super::scoring::ScoreTracker;
use super::waves::WaveSystem;
use crate::net;

#[derive(Debug, Clone)]
pub struct VisualEffect {
    pub x: u16,
    pub y: u16,
    pub text: String,
    pub color: ratatui::style::Color,
    pub expires_at: Instant,
}

impl VisualEffect {
    pub fn new(x: u16, y: u16, text: String, color: ratatui::style::Color, ttl_ms: u64) -> Self {
        Self {
            x,
            y,
            text,
            color,
            expires_at: Instant::now() + std::time::Duration::from_millis(ttl_ms),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActionLogEntry {
    pub tool_name: String,
    pub attack_name: String,
    pub visual: String,
}

pub struct GameState {
    pub combo: ComboSystem,
    pub waves: WaveSystem,
    pub cards: CardSystem,
    pub score: ScoreTracker,
    pub enemies: Vec<Enemy>,
    pub effects: Vec<VisualEffect>,
    pub action_log: Vec<ActionLogEntry>,
    pub total_tool_calls: u64,
    pub total_kills: u64,
    pub session_start: Instant,
    pub game_area_width: u16,
    pub game_area_height: u16,
    pub companions: Vec<Companion>,
    pub is_running: bool,
    pub session_ended: bool,
    pub best_moment: Option<String>,
    pub nuke_frames: u32,
    // CC-specific tracking
    pub tokens_consumed: u64,
    pub tokens_since_last_attack: u64,
    pub agents_spawned: u32,
    pub edits_streak: u32,
    pub last_tool: Option<String>,
    pub recent_tools: Vec<String>,
    pub tool_counts: std::collections::HashMap<String, u32>,
    pub notify_count: u64,
    pub last_autotick: Instant,
}

#[derive(Debug, Clone)]
pub struct Companion {
    pub x: u16,
    pub y: u16,
}

impl GameState {
    pub fn new(width: u16, height: u16) -> Self {
        let mut state = Self {
            combo: ComboSystem::new(10),
            waves: WaveSystem::new(),
            cards: CardSystem::new(),
            score: ScoreTracker::new(),
            enemies: Vec::new(),
            effects: Vec::new(),
            action_log: Vec::new(),
            total_tool_calls: 0,
            total_kills: 0,
            session_start: Instant::now(),
            game_area_width: width,
            game_area_height: height,
            companions: Vec::new(),
            is_running: true,
            session_ended: false,
            best_moment: None,
            nuke_frames: 0,
            tokens_consumed: 0,
            tokens_since_last_attack: 0,
            agents_spawned: 0,
            edits_streak: 0,
            last_tool: None,
            recent_tools: Vec::new(),
            tool_counts: std::collections::HashMap::new(),
            notify_count: 0,
            last_autotick: Instant::now(),
        };
        state.cards.generate_offering(false);
        state.write_cards_file();
        state
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.game_area_width = width;
        self.game_area_height = height;
    }

    pub fn process_notify(&mut self, message: &str) {
        self.notify_count += 1;
        // Parse "Tokens used: X" or similar patterns
        if let Some(tokens) = parse_tokens(message) {
            self.tokens_consumed += tokens;
            self.tokens_since_last_attack += tokens;
        } else {
            // Each notify event ≈ 100 tokens estimate
            self.tokens_consumed += 100;
            self.tokens_since_last_attack += 100;
        }
    }

    pub fn process_tool_event(&mut self, tool_name: &str, input: Option<&str>) {
        if self.cards.pending_selection || self.session_ended {
            return;
        }

        // Failsafe: if all enemies dead and no cards pending, advance wave
        if self.waves.current_wave > 0 && self.waves.enemies_alive == 0 {
            self.waves.total_waves_cleared += 1;
            if self.waves.should_offer_cards() {
                let is_boss = self.waves.current_wave % 10 == 0;
                self.cards.generate_offering(is_boss);
                self.write_cards_file();
                return;
            }
            self.start_next_wave();
        }

        // If tool not unlocked, just track stats but don't attack
        let tool_unlocked = self.cards.tool_unlocked(tool_name);
        if !tool_unlocked {
            self.total_tool_calls += 1;
            self.last_tool = Some(tool_name.to_string());
            // still count agents for hive_mind tracking
            if tool_name == "Agent" {
                self.agents_spawned += 1;
            }
            return;
        }

        self.total_tool_calls += 1;

        // Track tool stats
        *self.tool_counts.entry(tool_name.to_string()).or_insert(0) += 1;
        if tool_name == "Agent" {
            self.agents_spawned += 1;
        }
        if tool_name == "Edit" {
            self.edits_streak += 1;
        } else {
            self.edits_streak = 0;
        }
        self.recent_tools.push(tool_name.to_string());
        if self.recent_tools.len() > 10 {
            self.recent_tools.remove(0);
        }

        // Estimate tokens per tool call (rough heuristic)
        let est_tokens = match tool_name {
            "Read" => 800,
            "Edit" => 400,
            "Write" => 600,
            "Bash" => 300,
            "Grep" | "Glob" => 200,
            "Agent" => 2000,
            "WebFetch" | "WebSearch" => 1500,
            _ => 250,
        };
        self.tokens_consumed += est_tokens;
        self.tokens_since_last_attack += est_tokens;

        // Clear old effects from previous event
        self.effects.clear();
        self.nuke_frames = 0;

        // Check combo timeout (wall-clock based)
        if let Some(bonus) = self.combo.check_timeout() {
            let bonus_score = self.score.add_combo_break_bonus(bonus);
            self.effects.push(VisualEffect::new(
                self.game_area_width / 2,
                self.game_area_height / 2,
                format!("BREAK! +{}", bonus_score),
                ratatui::style::Color::Cyan,
                2000,
            ));
        }

        let attack = combat::tool_to_attack(tool_name, input);

        if matches!(attack, AttackType::Backfire) {
            let enemy = Enemy::new(
                EnemyType::LintBug,
                self.game_area_width / 2,
                self.game_area_height / 2,
                1.0,
            );
            self.enemies.push(enemy);
            self.waves.enemies_alive += 1;
            self.action_log_push(tool_name, &attack);
            return;
        }

        if matches!(attack, AttackType::Meltdown) {
            for enemy in &mut self.enemies {
                if enemy.alive && enemy.enemy_type == EnemyType::Boss {
                    let heal = enemy.max_hp / 2;
                    enemy.hp = (enemy.hp + heal).min(enemy.max_hp);
                }
            }
            self.action_log_push(tool_name, &attack);
            return;
        }

        if matches!(attack, AttackType::Summon) {
            self.companions.push(Companion {
                x: self.game_area_width / 2,
                y: self.game_area_height - 1,
            });
            self.action_log_push(tool_name, &attack);
            self.combo.increment();

            // Subagent Storm: Agent spawn = AOE
            if self.cards.has_card("subagent_storm") {
                for enemy in self.enemies.iter_mut().filter(|e| e.alive) {
                    let dmg = enemy.take_damage(20);
                    if dmg > 0 {
                        self.effects.push(VisualEffect::new(
                            enemy.x,
                            enemy.y.saturating_sub(1),
                            format!("-{}", dmg),
                            ratatui::style::Color::Magenta,
                            1500,
                        ));
                    }
                }
            }
            // Recursive Strike: Agent during combo = combo*3 AOE
            if self.cards.has_card("recursive_strike") && self.combo.count > 0 {
                let dmg = (self.combo.count as i32) * 3;
                for enemy in self.enemies.iter_mut().filter(|e| e.alive) {
                    enemy.take_damage(dmg);
                }
            }
            return;
        }

        if matches!(attack, AttackType::NuclearStrike) {
            self.nuke_frames = 1;
        }

        self.combo.increment();
        let combo_mult = self.combo.tier.multiplier();

        // Compute dynamic bonus damage
        let attacks_made = self.total_tool_calls as u32;
        let session_secs = self.session_duration_secs();
        let mut bonus = self.cards.bonus_damage(
            self.tokens_consumed,
            self.agents_spawned,
            self.total_tool_calls,
            attacks_made,
            session_secs,
        );

        // Refactor Streak: 3+ Edits in a row = +9 bonus on this Edit (= 4x)
        if self.cards.has_card("refactor_streak") && tool_name == "Edit" && self.edits_streak >= 3 {
            bonus += 9;
        }

        // TDD Master: Edit then Bash(test) = double
        let tdd_double = self.cards.has_card("tdd_master")
            && tool_name == "Bash"
            && self.last_tool.as_deref() == Some("Edit")
            && matches!(attack, AttackType::HolyLight);

        // Grep Storm: Grep/Glob hits all
        let grep_aoe = self.cards.has_card("grep_storm") && matches!(attack, AttackType::ScanPulse);

        // Speed Reader: Read hits 2 enemies (handled by faking AOE)
        let speed_reader = self.cards.has_card("speed_reader") && tool_name == "Read";

        // Greenfield: Write damage 5 -> 10
        let greenfield_bonus = if self.cards.has_card("greenfield") && tool_name == "Write" { 5 } else { 0 };

        // Architect: Edit doubles
        let architect = self.cards.has_card("architect") && tool_name == "Edit";

        // Build Cannon: build damage 30 -> 50
        let build_cannon_bonus = if self.cards.has_card("build_cannon") && matches!(attack, AttackType::NuclearStrike) { 20 } else { 0 };

        let mut effective_combo = combo_mult;
        if tdd_double || architect {
            effective_combo *= 2.0;
        }

        let force_aoe = grep_aoe || speed_reader;

        let result = combat::execute_attack(
            &attack,
            &mut self.enemies,
            effective_combo,
            bonus + greenfield_bonus + build_cannon_bonus,
            self.cards.crit_chance(),
            self.cards.has_overkill(),
            self.cards.has_burn(),
            self.game_area_width,
            self.game_area_height,
            force_aoe,
        );

        // Context Burn: every 5k tokens since last attack = AOE = combo count
        if self.cards.has_card("context_burn") && self.tokens_since_last_attack >= 5000 {
            let bursts = (self.tokens_since_last_attack / 5000) as i32;
            let dmg = bursts * (self.combo.count as i32).max(1);
            for enemy in self.enemies.iter_mut().filter(|e| e.alive) {
                enemy.take_damage(dmg);
            }
            self.tokens_since_last_attack %= 5000;
        }

        // Compactor: every 20k tokens triggers nuke
        if self.cards.has_card("compactor") && self.tokens_consumed % 20000 < est_tokens {
            self.nuke_frames = 1;
            for enemy in self.enemies.iter_mut().filter(|e| e.alive) {
                enemy.take_damage(30);
            }
        }

        // Swarm: each companion attacks 3 enemies
        let attacks_per_companion = if self.cards.has_card("swarm") { 3 } else { 1 };
        for _companion in &self.companions {
            let mut hits = 0;
            for enemy in self.enemies.iter_mut().filter(|e| e.alive) {
                if hits >= attacks_per_companion { break; }
                let dmg = enemy.take_damage(2);
                if dmg > 0 {
                    self.effects.push(VisualEffect::new(
                        enemy.x,
                        enemy.y.saturating_sub(1),
                        format!("-{}", dmg),
                        ratatui::style::Color::Magenta,
                        1200,
                    ));
                }
                if !enemy.alive {
                    self.total_kills += 1;
                    self.waves.on_enemy_killed();
                }
                hits += 1;
            }
        }

        self.tokens_since_last_attack = 0;

        for (enemy_id, dmg) in &result.damage_dealt {
            if let Some(enemy) = self.enemies.iter().find(|e| e.id == *enemy_id) {
                let color = if result.is_crit {
                    ratatui::style::Color::Yellow
                } else {
                    self.combo.tier.color()
                };
                let text = if result.is_crit {
                    format!("*-{}", dmg)
                } else {
                    format!("-{}", dmg)
                };
                self.effects.push(VisualEffect::new(
                    enemy.x,
                    enemy.y.saturating_sub(1),
                    text,
                    color,
                    1500,
                ));
            }
        }

        for enemy_id in &result.kills {
            self.total_kills += 1;
            self.waves.on_enemy_killed();

            if let Some(enemy) = self.enemies.iter().find(|e| e.id == *enemy_id) {
                let kill_score = self.score.add_kill_score(
                    enemy.enemy_type.base_score(),
                    self.waves.current_wave,
                );
                self.effects.push(VisualEffect::new(
                    enemy.x,
                    enemy.y,
                    "💥".to_string(),
                    ratatui::style::Color::Red,
                    700,
                ));
                self.effects.push(VisualEffect::new(
                    enemy.x,
                    enemy.y.saturating_sub(1),
                    format!("+{}", kill_score),
                    ratatui::style::Color::Green,
                    1800,
                ));

                if enemy.enemy_type == EnemyType::Splitter {
                    let ex = enemy.x;
                    let ey = enemy.y;
                    for dx in [-1i16, 0, 1] {
                        let nx = (ex as i16 + dx).clamp(0, self.game_area_width as i16 - 1) as u16;
                        let mini = Enemy::new(EnemyType::Slime, nx, ey, 0.33);
                        self.enemies.push(mini);
                        self.waves.enemies_alive += 1;
                    }
                }

                let combo_count = self.combo.count;
                if combo_count > 10 {
                    let desc = format!("{}-hit combo on wave {}", combo_count, self.waves.current_wave);
                    if self
                        .best_moment
                        .as_ref()
                        .map_or(true, |b| desc.len() > b.len())
                    {
                        self.best_moment = Some(desc);
                    }
                }
            }
        }

        self.score.score_multiplier = self.cards.score_multiplier();
        self.action_log_push(tool_name, &attack);
        self.last_tool = Some(tool_name.to_string());

        // Check wave clear immediately
        self.check_wave_clear();
    }

    pub fn check_wave_clear(&mut self) {
        if !self.waves.is_wave_clear() || self.waves.current_wave == 0 {
            return;
        }

        self.waves.total_waves_cleared += 1;

        if self.waves.should_offer_cards() {
            let is_boss = self.waves.current_wave % 10 == 0;
            self.cards.generate_offering(is_boss);
            self.write_cards_file();
        } else {
            self.start_next_wave();
        }
    }

    fn action_log_push(&mut self, tool_name: &str, attack: &AttackType) {
        self.action_log.push(ActionLogEntry {
            tool_name: tool_name.to_string(),
            attack_name: attack.name().to_string(),
            visual: attack.visual().to_string(),
        });
        if self.action_log.len() > 5 {
            self.action_log.remove(0);
        }
    }

    pub fn start_next_wave(&mut self) {
        let w = self.game_area_width;
        let h = self.game_area_height;
        let new_enemies = self.waves.spawn_wave(w, h);
        self.enemies = new_enemies;
    }

    pub fn write_cards_file(&self) {
        if let Some(ref offering) = self.cards.offering {
            let pending = net::PendingCards {
                wave: self.waves.current_wave,
                cards: offering
                    .iter()
                    .enumerate()
                    .map(|(i, c)| net::CardOffer {
                        index: i,
                        name: c.name.to_string(),
                        description: c.description.to_string(),
                        rarity: c.rarity.name().to_string(),
                        category: c.category.name().to_string(),
                    })
                    .collect(),
            };
            if let Ok(json) = serde_json::to_string_pretty(&pending) {
                let _ = std::fs::write(net::cards_file_path(), json);
            }
        }
    }

    pub fn delete_cards_file(&self) {
        let _ = std::fs::remove_file(net::cards_file_path());
    }

    pub fn pick_card_external(&mut self, index: usize) {
        if self.cards.pending_selection {
            self.cards.select_card(index);
            self.delete_cards_file();
            self.on_card_selected();
        }
    }

    pub fn on_card_selected(&mut self) {
        let bonus = self.cards.combo_timeout_bonus();
        if bonus > 0 {
            self.combo.set_timeout(10 + bonus);
        }
        self.start_next_wave();
    }

    pub fn end_session(&mut self) {
        self.session_ended = true;
    }

    /// Called periodically (e.g. every 200ms) by the render loop.
    /// Returns true if anything changed and the screen should re-render.
    /// Drives autotick attacks if the Idle Hands card is held, and prunes expired effects.
    pub fn periodic_tick(&mut self) -> bool {
        let mut dirty = false;

        // Prune expired visual effects (wall-clock based).
        let before = self.effects.len();
        let now = std::time::Instant::now();
        self.effects.retain(|e| e.expires_at > now);
        if self.effects.len() != before {
            dirty = true;
        }

        if self.session_ended || self.cards.pending_selection {
            return dirty;
        }
        if self.waves.current_wave == 0 {
            return dirty;
        }

        // Auto-attack every 2s if card held
        if self.cards.autotick_enabled() {
            let now = std::time::Instant::now();
            let elapsed = now.duration_since(self.last_autotick).as_millis();
            if elapsed >= 2000 {
                self.last_autotick = now;
                dirty = true;
                // Find nearest enemy and deal 1 damage
                let cx = self.game_area_width / 2;
                let cy = self.game_area_height / 2;
                let target = self.enemies
                    .iter_mut()
                    .filter(|e| e.alive)
                    .min_by(|a, b| {
                        let da = a.distance_to_center(cx, cy);
                        let db = b.distance_to_center(cx, cy);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    });
                if let Some(enemy) = target {
                    let dmg = enemy.take_damage(1);
                    if dmg > 0 {
                        self.effects.push(VisualEffect::new(
                            enemy.x,
                            enemy.y.saturating_sub(1),
                            format!("-{}", dmg),
                            ratatui::style::Color::Gray,
                            1000,
                        ));
                    }
                    if !enemy.alive {
                        self.total_kills += 1;
                        self.waves.on_enemy_killed();
                        self.check_wave_clear();
                    }
                }
            }
        }

        dirty
    }

    pub fn session_duration_secs(&self) -> u64 {
        self.session_start.elapsed().as_secs()
    }

    pub fn format_duration(&self) -> String {
        let secs = self.session_duration_secs();
        if secs >= 3600 {
            format!("{}h{}m", secs / 3600, (secs % 3600) / 60)
        } else {
            format!("{}m", secs / 60)
        }
    }
}

fn parse_tokens(message: &str) -> Option<u64> {
    let lower = message.to_lowercase();
    for marker in &["tokens used:", "tokens:", "token count:"] {
        if let Some(idx) = lower.find(marker) {
            let rest = &message[idx + marker.len()..];
            let num: String = rest.chars().skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit() || *c == ',')
                .filter(|c| c.is_ascii_digit())
                .collect();
            if let Ok(n) = num.parse::<u64>() {
                return Some(n);
            }
        }
    }
    None
}
