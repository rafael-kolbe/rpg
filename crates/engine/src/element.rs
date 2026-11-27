//! The elemental table (`PLAN.md` §3, "Elementos"): what an element does to
//! another, by tier, relation and level. Pure arithmetic: the battle applies
//! the result when an elemental blow lands.
//!
//! - Tier 1: Fire, Water, Wind, Earth, in a cycle where each beats the next:
//!   Fire → Wind → Earth → Water → Fire.
//! - Tier 2: Lava, Ice, Lightning, Shadow (equal among themselves), Holy and
//!   Dark (each strong against the other), and Ghost, which beats itself
//!   (Ghost → Ghost: double damage, never absorbed) and cannot be hurt by
//!   Neutral attacks.
//! - Tier 3: Life and Death, Gravity and Plasma (each pair strong against
//!   each other).
//!
//! A combatant defends with one [`Attunement`] (Neutral 1 unless something
//! gives it an element); an attack may carry one [`Elemental`].

use serde::{Deserialize, Serialize};

/// An element.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    /// Tier 1; beats Wind.
    Fire,
    /// Tier 1; beats Fire.
    Water,
    /// Tier 1; beats Earth.
    Wind,
    /// Tier 1; beats Water.
    Earth,
    /// Tier 2.
    Lava,
    /// Tier 2.
    Ice,
    /// Tier 2.
    Lightning,
    /// Tier 2.
    Shadow,
    /// Tier 2; strong against Dark, and Dark against it.
    Holy,
    /// Tier 2; strong against Holy, and Holy against it.
    Dark,
    /// Tier 2; beats itself, and no Neutral attack hurts it.
    Ghost,
    /// Tier 3; its blows heal the striker. Paired with Death.
    Life,
    /// Tier 3; its blows take Dexterity. Paired with Plasma.
    Gravity,
    /// Tier 3; its blows bring statuses. Paired with Gravity.
    Plasma,
    /// Tier 3; its blows take MP and max MP. Paired with Life.
    Death,
}

impl Element {
    /// Every element, in the order the wiki lists them.
    pub const ALL: [Self; 15] = [
        Self::Fire,
        Self::Water,
        Self::Wind,
        Self::Earth,
        Self::Lava,
        Self::Ice,
        Self::Lightning,
        Self::Shadow,
        Self::Holy,
        Self::Dark,
        Self::Ghost,
        Self::Life,
        Self::Gravity,
        Self::Plasma,
        Self::Death,
    ];

    /// Its tier, 1 to 3.
    #[must_use]
    pub fn tier(self) -> u8 {
        match self {
            Self::Fire | Self::Water | Self::Wind | Self::Earth => 1,
            Self::Lava
            | Self::Ice
            | Self::Lightning
            | Self::Shadow
            | Self::Holy
            | Self::Dark
            | Self::Ghost => 2,
            Self::Life | Self::Gravity | Self::Plasma | Self::Death => 3,
        }
    }

    /// The element this one beats: the tier 1 cycle, and Ghost itself.
    #[must_use]
    pub fn beats(self) -> Option<Self> {
        match self {
            Self::Ghost => Some(Self::Ghost),
            Self::Fire => Some(Self::Wind),
            Self::Wind => Some(Self::Earth),
            Self::Earth => Some(Self::Water),
            Self::Water => Some(Self::Fire),
            _ => None,
        }
    }

    /// The element paired with this one: each is strong against the other.
    #[must_use]
    pub fn pair(self) -> Option<Self> {
        match self {
            Self::Holy => Some(Self::Dark),
            Self::Dark => Some(Self::Holy),
            Self::Life => Some(Self::Death),
            Self::Death => Some(Self::Life),
            Self::Gravity => Some(Self::Plasma),
            Self::Plasma => Some(Self::Gravity),
            _ => None,
        }
    }
}

/// How strong an element is, 1 to 4 ([`ElementLevel::weight`]).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(type = "number"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct ElementLevel(u8);

impl ElementLevel {
    /// Level 1, the weakest and the default.
    pub const ONE: Self = Self(1);
    /// Level 4, the strongest.
    pub const MAX: Self = Self(4);

    /// The level as a number, 1 to 4.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }

    /// Its weight: 1, 3, 6, 10. Each point of difference between two
    /// levels is 25% of damage.
    #[must_use]
    pub fn weight(self) -> u64 {
        match self.0 {
            1 => 1,
            2 => 3,
            3 => 6,
            _ => 10,
        }
    }
}

impl Default for ElementLevel {
    fn default() -> Self {
        Self::ONE
    }
}

impl TryFrom<u8> for ElementLevel {
    type Error = String;

    fn try_from(level: u8) -> Result<Self, Self::Error> {
        if (1..=4).contains(&level) {
            Ok(Self(level))
        } else {
            Err(format!("an element level goes from 1 to 4, not {level}"))
        }
    }
}

impl From<ElementLevel> for u8 {
    fn from(level: ElementLevel) -> Self {
        level.0
    }
}

/// The element an attack carries, and its level.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Elemental {
    /// The element.
    pub kind: Element,
    /// Its level.
    #[serde(default)]
    pub level: ElementLevel,
}

/// The element a combatant defends with: an element, or Neutral (no
/// element, only its level counts), and its level.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Attunement {
    /// The element; none for Neutral.
    #[serde(default)]
    pub kind: Option<Element>,
    /// Its level.
    #[serde(default)]
    pub level: ElementLevel,
}

/// A fraction damage is multiplied by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    /// Numerator.
    pub num: u64,
    /// Denominator, never 0.
    pub den: u64,
}

impl Ratio {
    /// Multiplies by one: no change.
    pub const ONE: Self = Self { num: 1, den: 1 };

    const fn new(num: u64, den: u64) -> Self {
        Self { num, den }
    }

    fn times(self, other: Self) -> Self {
        Self::new(self.num * other.num, self.den * other.den)
    }

    fn inverse(self) -> Self {
        Self::new(self.den, self.num)
    }

    /// `amount` multiplied by the fraction, rounded down.
    #[must_use]
    pub fn of(self, amount: u64) -> u64 {
        amount.saturating_mul(self.num) / self.den
    }

    /// Whether it raises damage.
    #[must_use]
    pub fn raises(self) -> bool {
        self.num > self.den
    }

    /// Whether it lowers damage.
    #[must_use]
    pub fn lowers(self) -> bool {
        self.num < self.den
    }
}

/// What an elemental attack does to a defender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Damage times this.
    Damage(Ratio),
    /// The defender's element beats the attack's: no damage at all.
    Immune,
    /// The same element: the defender heals the damage times this instead.
    Absorbed(Ratio),
}

/// What an attack of `attack` does to a defender of `defense`.
///
/// The parts multiply:
/// - **Level:** each point of weight above the defender's adds 25%; below,
///   the damage is divided the same way (Fire 1 against Water 4: 1 − 10 =
///   −9, ÷3.25).
/// - **Relation:** beating the defender's element doubles; a pair
///   (Holy ↔ Dark…) adds 50%; the defender's element beating the attack's
///   makes it immune, whatever the levels.
/// - **Tier:** a higher tier adds 50% (2 over 1), 100% (3 over 2) or 150%
///   (3 over 1); a lower one divides the same way.
///
/// Against Neutral only the level counts; the same element is absorbed,
/// except Ghost, which beats itself.
///
/// # Examples
///
/// ```
/// use engine::{Attunement, Element, ElementLevel, Elemental, element};
///
/// let plasma_4 = Elemental { kind: Element::Plasma, level: ElementLevel::MAX };
/// let earth_1 = Attunement { kind: Some(Element::Earth), level: ElementLevel::ONE };
/// // +225% for the levels, +150% for the tiers.
/// let element::Outcome::Damage(ratio) = element::outcome(plasma_4, earth_1) else {
///     panic!("plasma hurts earth");
/// };
/// assert_eq!(ratio.of(1000), 8125);
/// ```
#[must_use]
pub fn outcome(attack: Elemental, defense: Attunement) -> Outcome {
    let level = level_ratio(attack.level, defense.level);
    let Some(defending) = defense.kind else {
        return Outcome::Damage(level);
    };
    let beats = attack.kind.beats() == Some(defending);
    if defending == attack.kind && !beats {
        return Outcome::Absorbed(level);
    }
    if defending.beats() == Some(attack.kind) && !beats {
        return Outcome::Immune;
    }
    let relation = if beats {
        Ratio::new(2, 1)
    } else if attack.kind.pair() == Some(defending) {
        Ratio::new(3, 2)
    } else {
        Ratio::ONE
    };
    let tier = tier_ratio(attack.kind.tier(), defending.tier());
    Outcome::Damage(level.times(relation).times(tier))
}

/// What an attack without an element does to a defender of `defense`: the
/// plain damage, except against Ghost, which no Neutral attack hurts.
#[must_use]
pub fn neutral_outcome(defense: Attunement) -> Outcome {
    if defense.kind == Some(Element::Ghost) {
        Outcome::Immune
    } else {
        Outcome::Damage(Ratio::ONE)
    }
}

fn level_ratio(attack: ElementLevel, defense: ElementLevel) -> Ratio {
    let (attack, defense) = (attack.weight(), defense.weight());
    if attack >= defense {
        Ratio::new(4 + attack - defense, 4)
    } else {
        Ratio::new(4, 4 + defense - attack)
    }
}

fn tier_ratio(attack: u8, defense: u8) -> Ratio {
    let gain = |high: u8, low: u8| match (high, low) {
        (2, 1) => Ratio::new(3, 2),
        (3, 2) => Ratio::new(2, 1),
        (3, 1) => Ratio::new(5, 2),
        _ => Ratio::ONE,
    };
    if attack >= defense {
        gain(attack, defense)
    } else {
        gain(defense, attack).inverse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attack(kind: Element, level: u8) -> Elemental {
        Elemental {
            kind,
            level: ElementLevel::try_from(level).unwrap(),
        }
    }

    fn defense(kind: Option<Element>, level: u8) -> Attunement {
        Attunement {
            kind,
            level: ElementLevel::try_from(level).unwrap(),
        }
    }

    fn damage_of(attack: Elemental, defense: Attunement) -> u64 {
        match outcome(attack, defense) {
            Outcome::Damage(ratio) => ratio.of(1000),
            other => panic!("expected damage, got {other:?}"),
        }
    }

    #[test]
    fn all_lists_every_element_once() {
        // A new element fails to compile here until it joins `ALL`.
        let position = |element: Element| match element {
            Element::Fire => 0,
            Element::Water => 1,
            Element::Wind => 2,
            Element::Earth => 3,
            Element::Lava => 4,
            Element::Ice => 5,
            Element::Lightning => 6,
            Element::Shadow => 7,
            Element::Holy => 8,
            Element::Dark => 9,
            Element::Ghost => 10,
            Element::Life => 11,
            Element::Gravity => 12,
            Element::Plasma => 13,
            Element::Death => 14,
        };
        for (index, element) in Element::ALL.into_iter().enumerate() {
            assert_eq!(position(element), index);
        }
    }

    #[test]
    fn against_neutral_only_the_levels_count() {
        assert_eq!(damage_of(attack(Element::Fire, 3), defense(None, 1)), 2250);
        assert_eq!(damage_of(attack(Element::Fire, 1), defense(None, 1)), 1000);
        assert_eq!(
            damage_of(attack(Element::Plasma, 1), defense(None, 1)),
            1000
        );
    }

    #[test]
    fn a_lower_level_divides_the_damage() {
        // 1 − 10 = −9: ÷3.25, against Neutral 4.
        assert_eq!(damage_of(attack(Element::Fire, 1), defense(None, 4)), 307);
    }

    #[test]
    fn beating_the_element_doubles_and_being_beaten_is_immune() {
        assert_eq!(
            damage_of(attack(Element::Water, 1), defense(Some(Element::Fire), 1)),
            2000
        );
        assert_eq!(
            outcome(attack(Element::Fire, 4), defense(Some(Element::Water), 1)),
            Outcome::Immune
        );
    }

    #[test]
    fn pairs_hurt_each_other_by_half_again() {
        assert_eq!(
            damage_of(attack(Element::Holy, 1), defense(Some(Element::Dark), 1)),
            1500
        );
        assert_eq!(
            damage_of(attack(Element::Dark, 1), defense(Some(Element::Holy), 1)),
            1500
        );
    }

    #[test]
    fn a_higher_tier_raises_and_a_lower_one_divides() {
        assert_eq!(
            damage_of(attack(Element::Ice, 1), defense(Some(Element::Fire), 1)),
            1500
        );
        assert_eq!(
            damage_of(attack(Element::Fire, 1), defense(Some(Element::Ice), 1)),
            666
        );
        assert_eq!(
            damage_of(attack(Element::Life, 1), defense(Some(Element::Ice), 1)),
            2000
        );
        assert_eq!(
            damage_of(attack(Element::Fire, 1), defense(Some(Element::Death), 1)),
            400
        );
        // Tier 2 among themselves: equal.
        assert_eq!(
            damage_of(attack(Element::Lava, 1), defense(Some(Element::Shadow), 1)),
            1000
        );
    }

    #[test]
    fn the_same_element_is_absorbed_more_from_a_stronger_attack() {
        assert_eq!(
            outcome(attack(Element::Fire, 4), defense(Some(Element::Fire), 1)),
            Outcome::Absorbed(Ratio::new(13, 4))
        );
        assert_eq!(
            outcome(attack(Element::Fire, 1), defense(Some(Element::Fire), 4)),
            Outcome::Absorbed(Ratio::new(4, 13))
        );
    }

    #[test]
    fn ghost_beats_ghost_instead_of_absorbing_it() {
        assert_eq!(
            damage_of(attack(Element::Ghost, 1), defense(Some(Element::Ghost), 1)),
            2000
        );
    }

    #[test]
    fn no_neutral_attack_hurts_a_ghost() {
        assert_eq!(
            neutral_outcome(defense(Some(Element::Ghost), 1)),
            Outcome::Immune
        );
        assert_eq!(
            neutral_outcome(defense(Some(Element::Fire), 4)),
            Outcome::Damage(Ratio::ONE)
        );
        // An elemental blow still reaches it.
        assert_eq!(
            damage_of(attack(Element::Fire, 1), defense(Some(Element::Ghost), 1)),
            666
        );
    }

    #[test]
    fn levels_outside_1_to_4_are_refused() {
        assert!(ElementLevel::try_from(0).is_err());
        assert!(ElementLevel::try_from(5).is_err());
    }
}
