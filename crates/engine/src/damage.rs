//! Damage and healing formulas (see `PLAN.md` §3 "Dano").
//!
//! Pure integer functions. Multipliers are basis points: 10 000 = 100%.
//! [`crate::effects`] decides which of them apply to a given hit.

use utils::numbers::clamp_to_u8;

/// The damage cap.
pub(crate) const MAX_DAMAGE: u64 = 9999;
/// 100% in basis points.
pub(crate) const FULL_BP: u64 = 10_000;
/// Base critical multiplier: 130%.
pub(crate) const CRITICAL_BP: u64 = 13_000;
/// An echo's share of the spell's damage or healing: 50%, before Magic.
pub(crate) const ECHO_BP: u64 = 5_000;
/// Distracted multiplier, applied last: 150%.
pub(crate) const DISTRACTED_BP: u64 = 15_000;
/// Halving: elemental resistance, Guard, Barrier, Magic Barrier.
pub(crate) const HALF_BP: u64 = 5_000;

/// The most a Defense (or Magic Defense) takes off a blow, in basis points:
/// 90%, reached at 800 points.
pub(crate) const MAX_REDUCTION_BP: u64 = 9_000;

/// The share of a blow `defense` points take off, in basis points (`PLAN.md`,
/// Defesa): 0.25% a point up to 100 (25%), 0.18% up to 200 (43%), 0.12% up
/// to 300 (55%), then 0.07% a point, up to 90% at 800.
pub(crate) fn reduction_bp(defense: u16) -> u64 {
    let points = u64::from(defense);
    let bp = match points {
        0..=100 => 25 * points,
        101..=200 => 2_500 + 18 * (points - 100),
        201..=300 => 4_300 + 12 * (points - 200),
        _ => 5_500 + 7 * (points - 300),
    };
    bp.min(MAX_REDUCTION_BP)
}

/// `value` after `defense` took its share ([`reduction_bp`]).
pub(crate) fn soften(value: u64, defense: u16) -> u64 {
    scale(value, FULL_BP - reduction_bp(defense))
}

/// A blow's damage before its modifiers: `Attack × (1 + Power / 10)`,
/// softened by the Defense ([`soften`]). A basic attack has no power: the
/// Attack alone; each point of power adds a tenth of it, at any level.
pub(crate) fn after_defense(attack: u32, power: u16, defense: u16) -> u64 {
    soften(u64::from(attack) * (10 + u64::from(power)) / 10, defense)
}

/// How far a hit strays from the formula, either way, in basis points: 15%,
/// so the spread grows with the damage (70 → 59~80, 700 → 595~805).
pub(crate) const VARIANCE_BP: u64 = 1_500;

/// Random variance: between 85% and 115% of `value`, with `roll` in
/// `0..=255` from the lowest to the highest.
pub(crate) fn with_variance(value: u64, roll: u64) -> u64 {
    let bp = FULL_BP - VARIANCE_BP + 2 * VARIANCE_BP * roll.min(255) / 255;
    scale(value, bp)
}

/// Healing: `Power × 22 + (Level + Magic) × 6`. Not reduced by any defense.
pub(crate) fn heal(power: u16, level: u8, magic: u16) -> u64 {
    u64::from(power) * 22 + (u64::from(level) + u64::from(magic)) * 6
}

/// What an attribute adds to a critical hit (Strength) or an echo (Magic),
/// in basis points: 1% every 10 points (+25% at 255).
pub(crate) fn power_bp(points: u16) -> u64 {
    u64::from(points / 10) * 100
}

/// Multiplies by a basis-point factor.
pub(crate) fn scale(value: u64, bp: u64) -> u64 {
    value * bp / FULL_BP
}

/// Critical chance in percent:
/// `(Luck + Level − target Level) / 4 + equipment bonus`, clamped to 0..=100.
pub(crate) fn critical_chance(luck: u16, level: u8, target_level: u8, bonus: u8) -> u8 {
    let raw = (i32::from(luck) + i32::from(level) - i32::from(target_level)) / 4 + i32::from(bonus);
    clamp_to_u8(raw, 0, 100)
}

/// Hit chance, in basis points, when Precision and Evasion are even: 92%.
const EVEN_HIT_BP: i64 = 9_200;
/// What each point of Precision above the target's Evasion adds: 0.1%
/// (sure at +80).
const HIT_BP_PER_POINT: i64 = 10;
/// What each point of Evasion above the striker's Precision takes: 0.4%
/// (at the floor at −105).
const MISS_BP_PER_POINT: i64 = 40;
/// Lowest hit chance: Evasion never takes more than half.
const MIN_HIT_BP: i64 = 5_000;
/// Highest chance of a perfect dodge, in basis points: 25%.
const MAX_PERFECT_DODGE_BP: u32 = 2_500;
/// Lowest chance of a hostile status taking hold.
const MIN_STATUS_PERCENT: u8 = 5;

/// Physical hit chance in basis points, from the striker's Precision
/// against the target's Evasion (`PLAN.md`, Acerto): 92% when even, 0.1%
/// more a point of Precision above (100% at +80), 0.4% less a point of
/// Evasion above (50% at −105, the floor).
pub(crate) fn hit_chance_bp(precision: u16, evasion: u16) -> u16 {
    let gap = i64::from(precision) - i64::from(evasion);
    let bp = if gap >= 0 {
        EVEN_HIT_BP + HIT_BP_PER_POINT * gap
    } else {
        EVEN_HIT_BP + MISS_BP_PER_POINT * gap
    };
    u16::try_from(bp.clamp(MIN_HIT_BP, 10_000)).unwrap_or(10_000)
}

/// Chance of a perfect dodge in basis points: 0.04% a point of Luck and
/// 0.25% a point of the gear's (`PLAN.md`, Esquiva perfeita), at most 25%.
pub(crate) fn perfect_dodge_bp(luck: u16, gear: u16) -> u16 {
    let bp = (4 * u32::from(luck) + 25 * u32::from(gear)).min(MAX_PERFECT_DODGE_BP);
    u16::try_from(bp).unwrap_or(u16::MAX)
}

/// Chance of a hostile status taking hold, in percent:
/// `status accuracy − target Luck / 4`, clamped to 5..=100.
pub(crate) fn status_chance(accuracy: u8, target_luck: u16) -> u8 {
    let raw = i32::from(accuracy) - i32::from(target_luck) / 4;
    clamp_to_u8(raw, MIN_STATUS_PERCENT, 100)
}

/// Chance a Plasma blow's status takes hold, in percent: `accuracy +
/// (striker Luck − target Luck) / 4`, clamped to 5..=100. Both Lucks count:
/// a lucky striker lands more of them.
pub(crate) fn plasma_status_chance(accuracy: u8, striker_luck: u16, target_luck: u16) -> u8 {
    let raw = i32::from(accuracy) + (i32::from(striker_luck) - i32::from(target_luck)) / 4;
    clamp_to_u8(raw, MIN_STATUS_PERCENT, 100)
}

/// Gravity and Death damage is counted in these units: a point of
/// Agility (Gravity) or of MP and max MP (Death) per `UNIT`.
pub(crate) const GRAVITY_UNIT: u64 = 1_200;
/// See [`GRAVITY_UNIT`].
pub(crate) const DEATH_UNIT: u64 = 600;

/// What one point of Gravity or Death damage counts towards a lost point,
/// by the striker's element level: Gravity takes an Agility point every 120 / 100 /
/// 80 / 60 damage (of [`GRAVITY_UNIT`]), Death an MP point every 60 / 50 /
/// 40 / 30 (of [`DEATH_UNIT`]): the same 10 / 12 / 15 / 20.
pub(crate) fn drain_weight(level: crate::element::ElementLevel) -> u64 {
    match level.get() {
        1 => 10,
        2 => 12,
        3 => 15,
        _ => 20,
    }
}

/// HP a Life blow gives back to its striker: 100% of the damage dealt per
/// level (up to 400%). Not capped at 9999: only damage is.
pub(crate) fn life_drain(damage: u64, level: crate::element::ElementLevel) -> u64 {
    damage * u64::from(level.get())
}

/// Chance, in basis points, that a paralyzed combatant's action fails: 70%,
/// less 0.2% per point of Vitality (none from 350 on).
pub(crate) fn paralysis_fail_bp(vitality: u16) -> u64 {
    7_000_u64.saturating_sub(u64::from(vitality) * 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_point_of_power_adds_a_tenth_of_the_attack_and_defense_takes_a_share() {
        // A basic attack (no power) against Defense 0: the Attack itself.
        assert_eq!(after_defense(288, 0, 0), 288);
        // Heavy Strike (power 5): half as much again.
        assert_eq!(after_defense(288, 5, 0), 432);
        // Defense 100 takes a quarter; 300 a little more than half.
        assert_eq!(after_defense(288, 5, 100), 324);
        assert_eq!(after_defense(288, 5, 300), 194);
        // Never more than 90%.
        assert_eq!(after_defense(288, 5, 800), 43);
        assert_eq!(after_defense(288, 5, 2000), 43);
    }

    #[test]
    fn each_band_of_defense_takes_less_a_point_than_the_one_before() {
        assert_eq!(reduction_bp(0), 0);
        assert_eq!(reduction_bp(100), 2_500);
        assert_eq!(reduction_bp(200), 4_300);
        assert_eq!(reduction_bp(300), 5_500);
        assert_eq!(reduction_bp(800), 9_000);
        assert_eq!(reduction_bp(u16::MAX), 9_000);
    }

    #[test]
    fn variance_stays_within_15_percent_either_way() {
        assert_eq!(with_variance(700, 0), 595);
        assert_eq!(with_variance(700, 255), 805);
        assert_eq!(with_variance(70, 0), 59);
        assert_eq!(with_variance(70, 255), 80);
    }

    #[test]
    fn heal_matches_the_formula() {
        assert_eq!(heal(10, 20, 30), 10 * 22 + 50 * 6);
    }

    #[test]
    fn critical_then_distracted_multiply() {
        let critical = scale(1000, CRITICAL_BP);
        assert_eq!(scale(critical, DISTRACTED_BP), 1950);
    }

    #[test]
    fn even_precision_and_evasion_hit_92_percent_of_the_time() {
        assert_eq!(hit_chance_bp(120, 120), 9_200);
    }

    #[test]
    fn precision_above_evasion_reaches_a_sure_hit_at_80() {
        assert_eq!(hit_chance_bp(140, 100), 9_600);
        assert_eq!(hit_chance_bp(180, 100), 10_000);
        assert_eq!(hit_chance_bp(300, 1), 10_000);
    }

    #[test]
    fn evasion_above_precision_takes_at_most_half() {
        assert_eq!(hit_chance_bp(100, 150), 7_200);
        assert_eq!(hit_chance_bp(100, 205), 5_000);
        assert_eq!(hit_chance_bp(1, 300), 5_000);
    }

    #[test]
    fn a_perfect_dodge_comes_from_luck_and_rare_gear_up_to_a_quarter() {
        assert_eq!(perfect_dodge_bp(300, 0), 1_200);
        assert_eq!(perfect_dodge_bp(0, 100), 2_500);
        assert_eq!(perfect_dodge_bp(255, 100), 2_500);
    }

    #[test]
    fn status_chance_is_resisted_by_luck() {
        assert_eq!(status_chance(70, 20), 65);
        assert_eq!(status_chance(70, 100), 45);
        assert_eq!(status_chance(10, 255), 5);
    }

    #[test]
    fn critical_chance_follows_luck_and_level_gap() {
        assert_eq!(critical_chance(20, 10, 10, 0), 5);
        assert_eq!(critical_chance(20, 10, 10, 3), 8);
        // A much stronger target can push it to zero, never below.
        assert_eq!(critical_chance(4, 1, 99, 0), 0);
        assert_eq!(critical_chance(255, 99, 1, 100), 100);
    }
}
