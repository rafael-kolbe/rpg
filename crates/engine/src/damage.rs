//! Damage and healing formulas (FF7 structure, see `PLAN.md` §3 "Dano").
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
/// An echo's share of the spell's damage or healing: 50%, before Strength.
pub(crate) const ECHO_BP: u64 = 5_000;
/// Distracted multiplier, applied last: 150%.
pub(crate) const DISTRACTED_BP: u64 = 15_000;
/// Halving: elemental resistance, Guard, Barrier, Magic Barrier.
pub(crate) const HALF_BP: u64 = 5_000;

/// Physical base: `Attack + ⌊(Attack + Level) / 32⌋ × ⌊(Attack × Level) / 32⌋`.
pub(crate) fn physical_base(attack: u16, level: u8) -> u64 {
    let attack = u64::from(attack);
    let level = u64::from(level);
    attack + (attack + level) / 32 * (attack * level / 32)
}

/// Magical base: `6 × (Magic Attack + Level)`.
pub(crate) fn magical_base(magic_attack: u16, level: u8) -> u64 {
    6 * (u64::from(magic_attack) + u64::from(level))
}

/// Defense reduction: `Power × (512 − Defense) × base / (16 × 512)`.
pub(crate) fn after_defense(power: u16, defense: u16, base: u64) -> u64 {
    let remaining = 512 - u64::from(defense.min(511));
    u64::from(power) * remaining * base / (16 * 512)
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

/// What Strength adds to a critical hit or an echo, in basis points: 1%
/// every 10 points (+25% at 255).
pub(crate) fn strength_bp(strength: u16) -> u64 {
    u64::from(strength / 10) * 100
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

/// Guard chance in percent: `base + Luck / 10`, at most 100.
pub(crate) fn guard_chance(base: u8, luck: u16) -> u8 {
    clamp_to_u8(i32::from(base) + i32::from(luck / 10), 0, 100)
}

/// Lowest hit chance of a physical attack: never impossible.
const MIN_HIT_PERCENT: u8 = 25;
/// Lowest chance of a hostile status taking hold.
const MIN_STATUS_PERCENT: u8 = 5;

/// Physical hit chance in percent:
/// `weapon accuracy + (attacker Dexterity − target Agility) / 4 − evasion`,
/// clamped to 25..=100.
pub(crate) fn hit_chance(
    weapon_accuracy: u8,
    attacker_dex: u16,
    target_agility: u16,
    evasion: u8,
) -> u8 {
    let raw = i32::from(weapon_accuracy)
        + (i32::from(attacker_dex) - i32::from(target_agility)) / 4
        - i32::from(evasion);
    clamp_to_u8(raw, MIN_HIT_PERCENT, 100)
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

/// Chance of stealing an item, in percent: `40 + (thief Dexterity − target
/// Agility) + 3 × (thief level − target level)`, clamped to 5..=80.
pub(crate) fn steal_chance(
    thief_dex: u16,
    thief_level: u8,
    target_agility: u16,
    target_level: u8,
) -> u8 {
    let raw = 40 + i32::from(thief_dex) - i32::from(target_agility)
        + 3 * (i32::from(thief_level) - i32::from(target_level));
    clamp_to_u8(raw, 5, 80)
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
    fn stealing_grows_with_dexterity_and_level_within_5_and_80_percent() {
        assert_eq!(steal_chance(20, 5, 20, 4), 43);
        assert_eq!(steal_chance(20, 5, 20, 8), 31);
        assert_eq!(steal_chance(20, 5, 40, 20), 5);
        assert_eq!(steal_chance(90, 30, 20, 1), 80);
    }

    #[test]
    fn guard_chance_gains_a_point_per_10_luck() {
        assert_eq!(guard_chance(15, 0), 15);
        assert_eq!(guard_chance(15, 99), 24);
        assert_eq!(guard_chance(15, 255), 40);
        assert_eq!(guard_chance(95, 255), 100);
    }

    #[test]
    fn physical_base_matches_the_formula() {
        // 200 + ⌊299 / 32⌋ × ⌊19800 / 32⌋ = 200 + 9 × 618
        assert_eq!(physical_base(200, 99), 5762);
        // Low level: 20 + ⌊30 / 32⌋ × … = 20
        assert_eq!(physical_base(20, 10), 20);
    }

    #[test]
    fn magical_base_matches_the_formula() {
        assert_eq!(magical_base(40, 10), 300);
    }

    #[test]
    fn defense_scales_from_full_damage_to_almost_nothing() {
        // Basic attack (power 16) against Defense 0 keeps the whole base.
        assert_eq!(after_defense(16, 0, 5762), 5762);
        // Defense 100: 16 × 412 × 5762 / 8192
        assert_eq!(after_defense(16, 100, 5762), 4636);
        // Defense 511: only 1/512 remains.
        assert_eq!(after_defense(16, 511, 5762), 11);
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
    fn hit_chance_compares_dexterity_and_subtracts_evasion() {
        assert_eq!(hit_chance(95, 50, 50, 0), 95);
        assert_eq!(hit_chance(95, 50, 90, 5), 80);
    }

    #[test]
    fn hit_chance_never_drops_below_25_or_exceeds_100() {
        assert_eq!(hit_chance(100, 120, 40, 0), 100);
        assert_eq!(hit_chance(80, 1, 255, 50), 25);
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
