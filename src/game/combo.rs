use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComboTier {
    Normal,
    Heated,
    Blazing,
    Inferno,
    Godlike,
}

impl ComboTier {
    pub fn from_count(count: u32) -> Self {
        match count {
            0..=4 => Self::Normal,
            5..=9 => Self::Heated,
            10..=19 => Self::Blazing,
            20..=39 => Self::Inferno,
            _ => Self::Godlike,
        }
    }

    pub fn multiplier(&self) -> f64 {
        match self {
            Self::Normal => 1.0,
            Self::Heated => 1.5,
            Self::Blazing => 2.5,
            Self::Inferno => 4.0,
            Self::Godlike => 8.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Heated => "HEATED",
            Self::Blazing => "BLAZING",
            Self::Inferno => "INFERNO",
            Self::Godlike => "GODLIKE",
        }
    }

    pub fn color(&self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            Self::Normal => Color::White,
            Self::Heated => Color::Yellow,
            Self::Blazing => Color::Rgb(255, 165, 0),
            Self::Inferno => Color::Red,
            Self::Godlike => Color::Magenta,
        }
    }
}

pub struct ComboSystem {
    pub count: u32,
    pub last_event: Option<Instant>,
    pub timeout: Duration,
    pub tier: ComboTier,
    pub best_combo: u32,
    pub total_breaks: u32,
    pub last_break_bonus: Option<(u32, Instant)>,
    pub tier_changed_at: Option<Instant>,
}

impl ComboSystem {
    pub fn new(timeout_secs: u64) -> Self {
        Self {
            count: 0,
            last_event: None,
            timeout: Duration::from_secs(timeout_secs),
            tier: ComboTier::Normal,
            best_combo: 0,
            total_breaks: 0,
            last_break_bonus: None,
            tier_changed_at: None,
        }
    }

    pub fn increment(&mut self) -> ComboTier {
        self.count += 1;
        self.last_event = Some(Instant::now());
        if self.count > self.best_combo {
            self.best_combo = self.count;
        }
        let new_tier = ComboTier::from_count(self.count);
        if new_tier != self.tier {
            self.tier_changed_at = Some(Instant::now());
            self.tier = new_tier;
        }
        self.tier
    }

    pub fn check_timeout(&mut self) -> Option<u32> {
        if let Some(last) = self.last_event {
            if last.elapsed() >= self.timeout && self.count > 0 {
                let broken_count = self.count;
                let bonus = if broken_count >= 10 {
                    self.last_break_bonus = Some((broken_count, Instant::now()));
                    Some(broken_count)
                } else {
                    None
                };
                self.count = 0;
                self.tier = ComboTier::Normal;
                self.last_event = None;
                self.total_breaks += 1;
                return bonus;
            }
        }
        None
    }

    pub fn time_remaining(&self) -> Option<Duration> {
        self.last_event.map(|last| {
            let elapsed = last.elapsed();
            if elapsed >= self.timeout {
                Duration::ZERO
            } else {
                self.timeout - elapsed
            }
        })
    }

    pub fn extend_timeout(&mut self, extra: Duration) {
        self.timeout += extra;
    }

    pub fn set_timeout(&mut self, secs: u64) {
        self.timeout = Duration::from_secs(secs);
    }
}
