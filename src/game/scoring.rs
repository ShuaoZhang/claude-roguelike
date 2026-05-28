pub struct ScoreTracker {
    pub total_score: u64,
    pub wave_bonus_rate: f64,
    pub score_multiplier: f64,
}

impl ScoreTracker {
    pub fn new() -> Self {
        Self {
            total_score: 0,
            wave_bonus_rate: 0.05,
            score_multiplier: 1.0,
        }
    }

    pub fn add_kill_score(&mut self, base_score: u64, wave: u32) -> u64 {
        let wave_bonus = 1.0 + wave as f64 * self.wave_bonus_rate;
        let score = (base_score as f64 * wave_bonus * self.score_multiplier) as u64;
        self.total_score += score;
        score
    }

    pub fn add_attack_score(&mut self, damage: i32, combo_multiplier: f64) -> u64 {
        let score = (damage as f64 * combo_multiplier * self.score_multiplier) as u64;
        self.total_score += score;
        score
    }

    pub fn add_combo_break_bonus(&mut self, combo_count: u32) -> u64 {
        let bonus = (combo_count as u64) * 10;
        let score = (bonus as f64 * self.score_multiplier) as u64;
        self.total_score += score;
        score
    }
}
