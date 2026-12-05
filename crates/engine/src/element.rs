//! The elemental table (`PLAN.md` §3, "Elementos"): what an element does to
//! another, by relation and tier, at the defender's level. Pure arithmetic:
//! the battle applies the result when a blow lands.
//!
//! - Tier 1: Fire, Water, Wind, Earth, in a cycle where each beats the next:
//!   Fire → Wind → Earth → Water → Fire.
//! - Tier 2: Lava, Ice, Lightning, Shadow (equal among themselves; each
//!   also beats what its tier 1 relative beats: Lava and Fire beat Wind,
//!   Lightning and Wind beat Earth, Shadow and Earth beat Water, Ice and
//!   Water beat Fire, though the tier 1 element is not immune back), Holy and
//!   Dark (each strong against the other), and Ghost, which beats itself
//!   (Ghost → Ghost: double damage, never absorbed) and cannot be hurt by
//!   Neutral attacks.
//! - Tier 3: Life and Death, Gravity and Plasma (each pair strong against
//!   each other).
//!
//! A combatant defends with one [`Attunement`] (Neutral 1 unless something
//! gives it an element), whose level (1 to 4) is how dense its element is:
//! the higher, the less what beats it hurts and the more it resists lower
//! tiers. An attack may
//! carry one [`Element`], always at level 1. Relations move in steps of 25%
//! and tiers in steps of 10%, so any relation outweighs any tier; nothing
//! goes above 200%, so equipment and buffs (which multiply it) have room.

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
    /// Tier 2; beats Wind, like Fire; a minor weakness of Death.
    Lava,
    /// Tier 2; beats Fire, like Water; a minor weakness of Plasma.
    Ice,
    /// Tier 2; beats Earth, like Wind; a minor weakness of Gravity.
    Lightning,
    /// Tier 2; beats Water, like Earth; a minor weakness of Life.
    Shadow,
    /// Tier 2; strong against Dark, and Dark against it.
    Holy,
    /// Tier 2; strong against Holy, and Holy against it.
    Dark,
    /// Tier 2; beats itself, and no Neutral attack hurts it.
    Ghost,
    /// Tier 3; its blows heal the striker. Paired with Death.
    Life,
    /// Tier 3; its blows take Agility. Paired with Plasma.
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

    /// The tier 1 element this tier 2 one beats, as its tier 1 relative does
    /// (Lava, like Fire, beats Wind). Unlike [`Element::beats`], the beaten
    /// element is not immune back: it only strikes a tier below.
    #[must_use]
    pub fn overwhelms(self) -> Option<Self> {
        match self {
            Self::Lava => Some(Self::Wind),
            Self::Lightning => Some(Self::Earth),
            Self::Shadow => Some(Self::Water),
            Self::Ice => Some(Self::Fire),
            _ => None,
        }
    }

    /// Its kin across tiers 1 and 2: Fire and Lava, Water and Ice, Wind
    /// and Lightning, Earth and Shadow (the schools a mage masters together).
    #[must_use]
    pub fn kin(self) -> Option<Self> {
        match self {
            Self::Fire => Some(Self::Lava),
            Self::Lava => Some(Self::Fire),
            Self::Water => Some(Self::Ice),
            Self::Ice => Some(Self::Water),
            Self::Wind => Some(Self::Lightning),
            Self::Lightning => Some(Self::Wind),
            Self::Earth => Some(Self::Shadow),
            Self::Shadow => Some(Self::Earth),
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

    /// The tier 3 element this tier 2 one hits harder than its tier says (a
    /// minor weakness), so every tier 3 foe has a counter heroes can learn.
    #[must_use]
    pub fn undermines(self) -> Option<Self> {
        match self {
            Self::Lava => Some(Self::Death),
            Self::Shadow => Some(Self::Life),
            Self::Ice => Some(Self::Plasma),
            Self::Lightning => Some(Self::Gravity),
            _ => None,
        }
    }
}

/// How strongly a combatant is of its element, 1 to 4.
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

    /// Its column in a row of the table, 0 to 3.
    fn column(self) -> usize {
        usize::from(self.0 - 1)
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

/// The element a combatant defends with: an element, or Neutral (no
/// element: every blow lands whole), and its level.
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

    const fn percent(percent: u64) -> Self {
        Self {
            num: percent,
            den: 100,
        }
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

/// How an attack's element stands to the defender's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Relation {
    /// The attack's element beats the defender's.
    Beats,
    /// A pair: each strong against the other.
    Pair,
    /// A minor weakness ([`Element::undermines`]).
    Undermines,
    /// The attack's tier is this many above the defender's.
    Above(u8),
    /// Same tier, no relation.
    Even,
    /// The attack's tier is this many below the defender's.
    Below(u8),
    /// The defender's element beats the attack's.
    Beaten,
    /// The same element.
    Same,
}

// Percent of the damage by relation, against a defender of level 1 to 4.
const BEATS: [u64; 4] = [200, 200, 175, 150];
const PAIR: [u64; 4] = [200, 175, 150, 150];
const UNDERMINES: [u64; 4] = [150, 150, 125, 125];
const ONE_TIER_ABOVE: [u64; 4] = [120, 120, 110, 110];
const TWO_TIERS_ABOVE: [u64; 4] = [140, 130, 120, 120];
const ONE_TIER_BELOW: [u64; 4] = [90, 80, 70, 60];
const TWO_TIERS_BELOW: [u64; 4] = [80, 70, 60, 50];
/// Percent of the damage a Neutral blow deals to a Neutral defender: its
/// density resists blows as plain as itself (never below the floor of the
/// tiers, so a physical fighter still counts).
const NEUTRAL_ON_NEUTRAL: [u64; 4] = [100, 75, 50, 50];
/// Percent of the damage the same element heals instead.
const ABSORBS: [u64; 4] = [25, 50, 75, 100];

/// The tier a blow without an element strikes at: Neutral is no stronger
/// than tier 1, so a higher tier resists it as it resists Fire.
const NEUTRAL_TIER: u8 = 1;

/// What a blow of `attack` (none: Neutral, a blow without an element) does
/// to a defender of `defense`, by their relation, at the defender's level:
///
/// | Relation | Lv 1 | Lv 2 | Lv 3 | Lv 4 |
/// | --- | --- | --- | --- | --- |
/// | Beats (Fire → Wind, Lava → Wind, Ghost → Ghost) | 200% | 200% | 175% | 150% |
/// | Pair (Holy ↔ Dark…) | 200% | 175% | 150% | 150% |
/// | Minor weakness (Lava → Death…) | 150% | 150% | 125% | 125% |
/// | Tier 2 above (3 → 1) | 140% | 130% | 120% | 120% |
/// | Tier 1 above (2 → 1, 3 → 2) | 120% | 120% | 110% | 110% |
/// | Same tier, no relation | 100% | 100% | 100% | 100% |
/// | Tier 1 below | 90% | 80% | 70% | 60% |
/// | Tier 2 below | 80% | 70% | 60% | 50% |
/// | Beaten (Fire → Water) | immune | immune | immune | immune |
/// | Same element | heals 25% | 50% | 75% | 100% |
///
/// Neutral strikes as a tier 1 element with no relation, and no Neutral
/// blow hurts a Ghost. Against Neutral every elemental blow lands whole; a
/// Neutral blow deals 100 / 75 / 50 / 50%.
///
/// # Examples
///
/// ```
/// use engine::{Attunement, Element, ElementLevel, element};
///
/// let dark_3 = Attunement { kind: Some(Element::Dark), level: ElementLevel::try_from(3).unwrap() };
/// let element::Outcome::Damage(holy) = element::outcome(Some(Element::Holy), dark_3) else {
///     panic!("holy hurts dark");
/// };
/// assert_eq!(holy.of(100), 150);
/// ```
#[must_use]
pub fn outcome(attack: Option<Element>, defense: Attunement) -> Outcome {
    let at = |row: [u64; 4]| Ratio::percent(row[defense.level.column()]);
    let Some(defending) = defense.kind else {
        return match attack {
            None if defense.level != ElementLevel::ONE => Outcome::Damage(at(NEUTRAL_ON_NEUTRAL)),
            _ => Outcome::Damage(Ratio::ONE),
        };
    };
    if attack.is_none() && defending == Element::Ghost {
        return Outcome::Immune;
    }
    let damage = |row| Outcome::Damage(at(row));
    match relation(attack, defending) {
        Relation::Beats => damage(BEATS),
        Relation::Pair => damage(PAIR),
        Relation::Undermines => damage(UNDERMINES),
        Relation::Above(1) => damage(ONE_TIER_ABOVE),
        Relation::Above(_) => damage(TWO_TIERS_ABOVE),
        Relation::Even => Outcome::Damage(Ratio::ONE),
        Relation::Below(1) => damage(ONE_TIER_BELOW),
        Relation::Below(_) => damage(TWO_TIERS_BELOW),
        Relation::Beaten => Outcome::Immune,
        Relation::Same => Outcome::Absorbed(at(ABSORBS)),
    }
}

/// How `attack` (none: Neutral) stands to `defending`. Beating comes first:
/// Ghost beats Ghost instead of being absorbed.
fn relation(attack: Option<Element>, defending: Element) -> Relation {
    let Some(attack) = attack else {
        return by_tier(NEUTRAL_TIER, defending.tier());
    };
    if attack.beats() == Some(defending) || attack.overwhelms() == Some(defending) {
        Relation::Beats
    } else if attack == defending {
        Relation::Same
    } else if defending.beats() == Some(attack) {
        Relation::Beaten
    } else if attack.pair() == Some(defending) {
        Relation::Pair
    } else if attack.undermines() == Some(defending) {
        Relation::Undermines
    } else {
        by_tier(attack.tier(), defending.tier())
    }
}

fn by_tier(attack: u8, defense: u8) -> Relation {
    match attack.cmp(&defense) {
        std::cmp::Ordering::Greater => Relation::Above(attack - defense),
        std::cmp::Ordering::Equal => Relation::Even,
        std::cmp::Ordering::Less => Relation::Below(defense - attack),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defense(kind: Option<Element>, level: u8) -> Attunement {
        Attunement {
            kind,
            level: ElementLevel::try_from(level).unwrap(),
        }
    }

    /// Percent of the damage `attack` deals to `kind` at `level`.
    fn percent(attack: Option<Element>, kind: Element, level: u8) -> u64 {
        match outcome(attack, defense(Some(kind), level)) {
            Outcome::Damage(ratio) => ratio.of(100),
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
    fn against_neutral_every_elemental_blow_lands_whole() {
        for attack in [Some(Element::Fire), Some(Element::Plasma)] {
            assert_eq!(
                outcome(attack, defense(None, 4)),
                Outcome::Damage(Ratio::ONE)
            );
        }
    }

    #[test]
    fn a_denser_neutral_resists_neutral_blows_down_to_half() {
        assert_eq!(outcome(None, defense(None, 1)), Outcome::Damage(Ratio::ONE));
        let levels: Vec<u64> = (2..=4)
            .map(|level| match outcome(None, defense(None, level)) {
                Outcome::Damage(ratio) => ratio.of(100),
                other => panic!("expected damage, got {other:?}"),
            })
            .collect();
        assert_eq!(levels, [75, 50, 50]);
    }

    #[test]
    fn a_denser_element_softens_its_weakness() {
        let water = Some(Element::Water);
        let levels: Vec<u64> = (1..=4).map(|l| percent(water, Element::Fire, l)).collect();
        assert_eq!(levels, [200, 200, 175, 150]);
    }

    #[test]
    fn being_beaten_is_immune_at_any_level() {
        for level in 1..=4 {
            assert_eq!(
                outcome(Some(Element::Fire), defense(Some(Element::Water), level)),
                Outcome::Immune
            );
        }
    }

    #[test]
    fn a_counter_always_beats_a_higher_tier() {
        // The Injured Lich, Dark 3: Holy (its pair) over Gravity (a tier
        // above), at every level.
        for level in 1..=4 {
            let holy = percent(Some(Element::Holy), Element::Dark, level);
            let gravity = percent(Some(Element::Gravity), Element::Dark, level);
            assert!(holy > gravity, "level {level}: {holy} vs {gravity}");
        }
        assert_eq!(percent(Some(Element::Holy), Element::Dark, 3), 150);
    }

    #[test]
    fn a_minor_weakness_opens_a_tier_3_foe_to_a_tier_2_blow() {
        assert_eq!(percent(Some(Element::Ice), Element::Plasma, 4), 125);
        assert_eq!(percent(Some(Element::Lava), Element::Plasma, 4), 60);
        assert_eq!(percent(Some(Element::Lava), Element::Death, 1), 150);
        assert_eq!(percent(Some(Element::Holy), Element::Death, 1), 90);
    }

    #[test]
    fn a_tier_2_element_beats_what_its_tier_1_relative_beats() {
        assert_eq!(percent(Some(Element::Lava), Element::Wind, 1), 200);
        assert_eq!(percent(Some(Element::Lightning), Element::Earth, 1), 200);
        assert_eq!(percent(Some(Element::Shadow), Element::Water, 1), 200);
        assert_eq!(percent(Some(Element::Ice), Element::Fire, 4), 150);
        // The beaten element is not immune back: it strikes a tier below.
        assert_eq!(percent(Some(Element::Wind), Element::Lava, 1), 90);
    }

    #[test]
    fn tiers_raise_and_lower_by_their_distance() {
        assert_eq!(percent(Some(Element::Lava), Element::Fire, 1), 120);
        assert_eq!(percent(Some(Element::Plasma), Element::Earth, 4), 120);
        assert_eq!(percent(Some(Element::Fire), Element::Ice, 4), 60);
        assert_eq!(percent(Some(Element::Fire), Element::Death, 1), 80);
        assert_eq!(percent(Some(Element::Fire), Element::Death, 4), 50);
        assert_eq!(percent(Some(Element::Lava), Element::Shadow, 4), 100);
    }

    #[test]
    fn neutral_strikes_as_tier_1() {
        assert_eq!(
            outcome(None, defense(Some(Element::Fire), 4)),
            Outcome::Damage(Ratio::ONE)
        );
        assert_eq!(
            percent(None, Element::Lava, 1),
            percent(Some(Element::Fire), Element::Lava, 1)
        );
        assert_eq!(percent(None, Element::Plasma, 4), 50);
    }

    #[test]
    fn no_value_goes_above_200_percent() {
        let attacks = std::iter::once(None).chain(Element::ALL.into_iter().map(Some));
        for attack in attacks {
            for kind in Element::ALL {
                for level in 1..=4 {
                    if let Outcome::Damage(ratio) = outcome(attack, defense(Some(kind), level)) {
                        assert!(ratio.of(100) <= 200, "{attack:?} on {kind:?} {level}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_same_element_is_absorbed_more_by_a_higher_level() {
        assert_eq!(
            outcome(Some(Element::Fire), defense(Some(Element::Fire), 1)),
            Outcome::Absorbed(Ratio::percent(25))
        );
        assert_eq!(
            outcome(Some(Element::Fire), defense(Some(Element::Fire), 4)),
            Outcome::Absorbed(Ratio::percent(100))
        );
    }

    #[test]
    fn ghost_beats_ghost_instead_of_absorbing_it() {
        assert_eq!(percent(Some(Element::Ghost), Element::Ghost, 1), 200);
    }

    #[test]
    fn no_neutral_blow_hurts_a_ghost() {
        assert_eq!(
            outcome(None, defense(Some(Element::Ghost), 1)),
            Outcome::Immune
        );
        // An elemental blow still reaches it.
        assert_eq!(percent(Some(Element::Fire), Element::Ghost, 1), 90);
    }

    #[test]
    fn levels_outside_1_to_4_are_refused() {
        assert!(ElementLevel::try_from(0).is_err());
        assert!(ElementLevel::try_from(5).is_err());
    }
}
