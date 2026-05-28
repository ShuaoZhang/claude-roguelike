use super::enemies::{BurnStack, Enemy};

#[derive(Debug, Clone)]
pub enum AttackType {
    ScoutSlash,
    PrecisionStrike,
    HeavyBlow,
    Lightning,
    HolyLight,
    Backfire,
    NuclearStrike,
    Meltdown,
    Summon,
    SummonFinisher,
    ScanPulse,
    Meteor,
}

impl AttackType {
    pub fn base_damage(&self) -> i32 {
        match self {
            Self::ScoutSlash => 1,
            Self::PrecisionStrike => 3,
            Self::HeavyBlow => 5,
            Self::Lightning => 2,
            Self::HolyLight => 10,
            Self::Backfire => 0,
            Self::NuclearStrike => 30,
            Self::Meltdown => 0,
            Self::Summon => 0,
            Self::SummonFinisher => 20,
            Self::ScanPulse => 1,
            Self::Meteor => 8,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::ScoutSlash => "Scout Slash",
            Self::PrecisionStrike => "Precision Strike",
            Self::HeavyBlow => "Heavy Blow",
            Self::Lightning => "Lightning",
            Self::HolyLight => "Holy Light",
            Self::Backfire => "Backfire",
            Self::NuclearStrike => "Nuclear Strike",
            Self::Meltdown => "Meltdown",
            Self::Summon => "Summon",
            Self::SummonFinisher => "Summon Finisher",
            Self::ScanPulse => "Scan Pulse",
            Self::Meteor => "Meteor",
        }
    }

    pub fn visual(&self) -> &'static str {
        match self {
            Self::ScoutSlash => "->",
            Self::PrecisionStrike => "*",
            Self::HeavyBlow => "###",
            Self::Lightning => "!",
            Self::HolyLight => "***",
            Self::Backfire => "X",
            Self::NuclearStrike => "***",
            Self::Meltdown => "~",
            Self::Summon => "D",
            Self::SummonFinisher => "*",
            Self::ScanPulse => "o",
            Self::Meteor => "x",
        }
    }

    pub fn is_aoe(&self) -> bool {
        matches!(
            self,
            Self::HolyLight | Self::NuclearStrike | Self::SummonFinisher
        )
    }

    pub fn is_negative(&self) -> bool {
        matches!(self, Self::Backfire | Self::Meltdown)
    }
}

pub fn tool_to_attack(tool_name: &str, input: Option<&str>) -> AttackType {
    match tool_name {
        "Read" => AttackType::ScoutSlash,
        "Edit" => AttackType::PrecisionStrike,
        "Write" => AttackType::HeavyBlow,
        "Bash" => classify_bash(input),
        "Agent" => AttackType::Summon,
        "Grep" | "Glob" => AttackType::ScanPulse,
        "WebFetch" | "WebSearch" => AttackType::Meteor,
        _ => AttackType::Lightning,
    }
}

fn classify_bash(input: Option<&str>) -> AttackType {
    let input = match input {
        Some(s) => s.to_lowercase(),
        None => return AttackType::Lightning,
    };

    let is_test = input.contains("test")
        || input.contains("pytest")
        || input.contains("jest")
        || input.contains("cargo test")
        || input.contains("buck test");

    let is_build = input.contains("build")
        || input.contains("buck build")
        || input.contains("cargo build")
        || input.contains("make");

    if is_test {
        AttackType::HolyLight
    } else if is_build {
        AttackType::NuclearStrike
    } else {
        AttackType::Lightning
    }
}

pub struct AttackResult {
    pub damage_dealt: Vec<(u64, i32)>,
    pub kills: Vec<u64>,
    pub overkill_damage: i32,
    pub is_crit: bool,
}

pub fn execute_attack(
    attack: &AttackType,
    enemies: &mut [Enemy],
    combo_multiplier: f64,
    bonus_damage: i32,
    crit_chance: f64,
    has_overkill: bool,
    has_burn: bool,
    area_width: u16,
    area_height: u16,
    force_aoe: bool,
) -> AttackResult {
    let mut rng = rand::thread_rng();
    let is_crit = rand::Rng::gen_bool(&mut rng, crit_chance.min(1.0));
    let crit_mult = if is_crit { 3.0 } else { 1.0 };

    let raw_damage =
        ((attack.base_damage() + bonus_damage) as f64 * combo_multiplier * crit_mult) as i32;

    let mut damage_dealt = Vec::new();
    let mut kills = Vec::new();
    let mut overkill_damage = 0;

    if attack.is_negative() {
        return AttackResult {
            damage_dealt,
            kills,
            overkill_damage: 0,
            is_crit: false,
        };
    }

    let cx = area_width / 2;
    let cy = area_height / 2;

    if attack.is_aoe() || force_aoe {
        let remaining_damage = raw_damage;
        let alive: Vec<usize> = enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive)
            .map(|(i, _)| i)
            .collect();
        for &i in &alive {
            let dmg = enemies[i].take_damage(remaining_damage);
            damage_dealt.push((enemies[i].id, dmg));
            if !enemies[i].alive {
                kills.push(enemies[i].id);
            }
            if has_burn {
                enemies[i].burn_stacks.push(BurnStack {
                    damage_per_tick: 1,
                    ticks_remaining: 30,
                });
            }
        }
        let _ = remaining_damage;
    } else {
        let target = enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive)
            .min_by(|(_, a), (_, b)| {
                let da = a.distance_to_center(cx, cy);
                let db = b.distance_to_center(cx, cy);
                da.partial_cmp(&db)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.hp.cmp(&b.hp))
            })
            .map(|(i, _)| i);

        if let Some(idx) = target {
            let mut remaining = raw_damage;

            let dmg = enemies[idx].take_damage(remaining);
            damage_dealt.push((enemies[idx].id, dmg));
            if has_burn {
                enemies[idx].burn_stacks.push(BurnStack {
                    damage_per_tick: 1,
                    ticks_remaining: 30,
                });
            }

            if !enemies[idx].alive {
                kills.push(enemies[idx].id);
                remaining -= dmg;
                overkill_damage = remaining;

                if has_overkill && remaining > 0 {
                    let next_target = enemies
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| e.alive)
                        .min_by(|(_, a), (_, b)| {
                            a.distance_to_center(cx, cy)
                                .partial_cmp(&b.distance_to_center(cx, cy))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|(i, _)| i);

                    if let Some(next_idx) = next_target {
                        let overflow_dmg = enemies[next_idx].take_damage(remaining);
                        damage_dealt.push((enemies[next_idx].id, overflow_dmg));
                        if !enemies[next_idx].alive {
                            kills.push(enemies[next_idx].id);
                        }
                    }
                }
            }
        }
    }

    AttackResult {
        damage_dealt,
        kills,
        overkill_damage,
        is_crit,
    }
}
