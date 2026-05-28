use super::enemies::{spawn_enemies, Enemy, EnemyType};

pub struct WaveSystem {
    pub current_wave: u32,
    pub enemies_alive: usize,
    pub total_waves_cleared: u32,
}

impl WaveSystem {
    pub fn new() -> Self {
        Self {
            current_wave: 0,
            enemies_alive: 0,
            total_waves_cleared: 0,
        }
    }

    pub fn spawn_wave(&mut self, width: u16, height: u16) -> Vec<Enemy> {
        self.current_wave += 1;
        let wave = self.current_wave;

        let count = (2.0 + wave as f64 * 1.2).floor() as usize;
        let count = count.min(20);
        let hp_scale = 1.0 + (wave.saturating_sub(10) as f64 * 0.1);

        let is_boss_wave = wave % 10 == 0;
        let mut enemies = Vec::new();

        if is_boss_wave {
            let boss_hp_scale = hp_scale * (1.0 + wave as f64 * 0.05);
            enemies.extend(spawn_enemies(EnemyType::Boss, 1, width, height, boss_hp_scale));
            let filler = count.saturating_sub(1).max(3);
            enemies.extend(self.spawn_mixed(filler, wave, width, height, hp_scale));
        } else {
            enemies.extend(self.spawn_mixed(count, wave, width, height, hp_scale));
        }

        self.enemies_alive = enemies.len();
        enemies
    }

    fn spawn_mixed(
        &self,
        count: usize,
        wave: u32,
        width: u16,
        height: u16,
        hp_scale: f64,
    ) -> Vec<Enemy> {
        let mut enemies = Vec::new();
        let mut remaining = count;

        if wave >= 7 && remaining > 2 {
            let golems = (remaining / 5).max(1).min(3);
            enemies.extend(spawn_enemies(EnemyType::Golem, golems, width, height, hp_scale));
            remaining -= golems;

            let splitters = (remaining / 4).max(1).min(2);
            enemies.extend(spawn_enemies(EnemyType::Splitter, splitters, width, height, hp_scale));
            remaining -= splitters;
        }

        if wave >= 4 && remaining > 1 {
            let skeletons = remaining / 2;
            enemies.extend(spawn_enemies(EnemyType::Skeleton, skeletons, width, height, hp_scale));
            remaining -= skeletons;
        }

        if remaining > 0 {
            enemies.extend(spawn_enemies(EnemyType::Slime, remaining, width, height, hp_scale));
        }

        if wave >= 5 && rand::Rng::gen_bool(&mut rand::thread_rng(), 0.15) {
            enemies.extend(spawn_enemies(EnemyType::GoldenBat, 1, width, height, hp_scale));
        }

        if wave >= 8 && rand::Rng::gen_bool(&mut rand::thread_rng(), 0.2) {
            enemies.extend(spawn_enemies(EnemyType::TimerGhost, 1, width, height, hp_scale));
        }

        enemies
    }

    pub fn on_enemy_killed(&mut self) {
        self.enemies_alive = self.enemies_alive.saturating_sub(1);
    }

    pub fn is_wave_clear(&self) -> bool {
        self.enemies_alive == 0
    }

    pub fn should_offer_cards(&self) -> bool {
        self.total_waves_cleared > 0 && self.total_waves_cleared % 3 == 0
    }
}
