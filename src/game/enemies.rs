use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyType {
    Slime,
    Skeleton,
    Golem,
    Splitter,
    TimerGhost,
    GoldenBat,
    LintBug,
    Boss,
}

impl EnemyType {
    pub fn char(&self) -> &'static str {
        match self {
            Self::Slime => "👾",
            Self::Skeleton => "💀",
            Self::Golem => "🗿",
            Self::Splitter => "🔮",
            Self::TimerGhost => "👻",
            Self::GoldenBat => "🦇",
            Self::LintBug => "🐛",
            Self::Boss => "👑",
        }
    }

    pub fn char_width(&self) -> u16 {
        2
    }

    pub fn base_hp(&self) -> i32 {
        match self {
            Self::Slime => 3,
            Self::Skeleton => 8,
            Self::Golem => 25,
            Self::Splitter => 10,
            Self::TimerGhost => 12,
            Self::GoldenBat => 4,
            Self::LintBug => 2,
            Self::Boss => 150,
        }
    }

    pub fn base_score(&self) -> u64 {
        match self {
            Self::Slime => 10,
            Self::Skeleton => 25,
            Self::Golem => 100,
            Self::Splitter => 15,
            Self::TimerGhost => 200,
            Self::GoldenBat => 50,
            Self::LintBug => 5,
            Self::Boss => 500,
        }
    }

    pub fn move_speed(&self) -> u32 {
        0
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Slime => "Slime",
            Self::Skeleton => "Skeleton",
            Self::Golem => "Golem",
            Self::Splitter => "Splitter",
            Self::TimerGhost => "Ghost",
            Self::GoldenBat => "GoldenBat",
            Self::LintBug => "LintBug",
            Self::Boss => "BOSS",
        }
    }

    pub fn color(&self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            Self::Slime => Color::Green,
            Self::Skeleton => Color::White,
            Self::Golem => Color::Gray,
            Self::Splitter => Color::Magenta,
            Self::TimerGhost => Color::Cyan,
            Self::GoldenBat => Color::Yellow,
            Self::LintBug => Color::Red,
            Self::Boss => Color::Rgb(255, 215, 0),
        }
    }
}

static NEXT_ENEMY_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct Enemy {
    pub id: u64,
    pub enemy_type: EnemyType,
    pub hp: i32,
    pub max_hp: i32,
    pub x: u16,
    pub y: u16,
    pub alive: bool,
    pub move_timer: u32,
    pub timer: Option<u32>,
    pub burn_stacks: Vec<BurnStack>,
}

#[derive(Debug, Clone)]
pub struct BurnStack {
    pub damage_per_tick: i32,
    pub ticks_remaining: u32,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType, x: u16, y: u16, hp_scale: f64) -> Self {
        let base_hp = (enemy_type.base_hp() as f64 * hp_scale) as i32;
        let id = NEXT_ENEMY_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            id,
            enemy_type,
            hp: base_hp,
            max_hp: base_hp,
            x,
            y,
            alive: true,
            move_timer: 0,
            timer: if enemy_type == EnemyType::TimerGhost {
                Some(300)
            } else {
                None
            },
            burn_stacks: Vec::new(),
        }
    }

    pub fn take_damage(&mut self, damage: i32) -> i32 {
        let actual = damage.min(self.hp);
        self.hp -= actual;
        if self.hp <= 0 {
            self.alive = false;
        }
        actual
    }

    pub fn tick_movement(&mut self, width: u16, height: u16) {
        let speed = self.enemy_type.move_speed();
        if speed == 0 {
            return;
        }
        self.move_timer += 1;
        if self.move_timer < speed {
            return;
        }
        self.move_timer = 0;

        let mut rng = rand::thread_rng();
        match self.enemy_type {
            EnemyType::GoldenBat => {
                self.x = if rng.gen_bool(0.5) {
                    self.x.saturating_add(1).min(width - 1)
                } else {
                    self.x.saturating_sub(1)
                };
            }
            EnemyType::Skeleton => {
                let dir = rng.gen_range(0..4);
                match dir {
                    0 => self.y = self.y.saturating_sub(1),
                    1 => self.y = (self.y + 1).min(height - 1),
                    2 => self.x = self.x.saturating_sub(1),
                    _ => self.x = (self.x + 1).min(width - 1),
                }
            }
            _ => {
                let dx: i16 = rng.gen_range(-1..=1);
                let dy: i16 = rng.gen_range(-1..=1);
                self.x = (self.x as i16 + dx).clamp(0, width as i16 - 1) as u16;
                self.y = (self.y as i16 + dy).clamp(0, height as i16 - 1) as u16;
            }
        }
    }

    pub fn tick_timer(&mut self) -> bool {
        if let Some(ref mut t) = self.timer {
            if *t > 0 {
                *t -= 1;
            }
            if *t == 0 {
                self.alive = false;
                return true;
            }
        }
        false
    }

    pub fn tick_burns(&mut self) -> i32 {
        let mut total_damage = 0;
        self.burn_stacks.retain_mut(|b| {
            total_damage += b.damage_per_tick;
            b.ticks_remaining -= 1;
            b.ticks_remaining > 0
        });
        if total_damage > 0 {
            self.hp -= total_damage;
            if self.hp <= 0 {
                self.alive = false;
            }
        }
        total_damage
    }

    pub fn distance_to_center(&self, cx: u16, cy: u16) -> f64 {
        let dx = (self.x as f64) - (cx as f64);
        let dy = (self.y as f64) - (cy as f64);
        (dx * dx + dy * dy).sqrt()
    }
}

pub fn spawn_enemies(
    enemy_type: EnemyType,
    count: usize,
    width: u16,
    height: u16,
    hp_scale: f64,
) -> Vec<Enemy> {
    let grid_w = (width / 2).max(1);
    let mut slots: Vec<(u16, u16)> = Vec::new();
    for y in 0..height {
        for x in 0..grid_w {
            slots.push((x, y));
        }
    }
    use rand::seq::SliceRandom;
    slots.shuffle(&mut rand::thread_rng());

    slots
        .into_iter()
        .take(count)
        .map(|(x, y)| Enemy::new(enemy_type, x, y, hp_scale))
        .collect()
}
