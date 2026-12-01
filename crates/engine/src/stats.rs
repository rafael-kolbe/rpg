//! Attributes and the stats derived from them (FF7 model, see `PLAN.md` §3).

use serde::{Deserialize, Serialize};

/// Highest level a character can reach.
pub(crate) const MAX_LEVEL: u8 = 99;
/// Highest value of a primary attribute.
pub(crate) const MAX_ATTRIBUTE: u16 = 255;
/// Highest max HP. Heroes pass 9999 too (a tank may outlast a 9999 blow);
/// only a single hit or heal is capped, at 9999.
pub const MAX_HP: u32 = 999_999;
/// Highest max MP: no cap of its own, only the number's.
pub const MAX_MP: u16 = u16::MAX;
/// Highest Defense / Magic Defense.
pub(crate) const MAX_DEFENSE: u16 = 511;
/// Weapon accuracy when the equipment does not say otherwise.
pub(crate) const DEFAULT_WEAPON_ACCURACY: u8 = 95;

/// Primary attributes, each in `1..=255`.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Attributes {
    /// Close-range power (Attack = Strength + weapon), and the strength of
    /// a critical hit and of an echo.
    pub strength: u16,
    /// Accuracy, and long-range power (Attack = Dexterity + weapon).
    pub dexterity: u16,
    /// ATB speed and evasion.
    pub agility: u16,
    /// Physical toughness (Defense = Vitality + armor), max HP and the HP
    /// items restore.
    pub vitality: u16,
    /// Magic Attack and healing power.
    pub magic: u16,
    /// Magical toughness (Magic Defense = Spirit + armor), max MP and the MP
    /// items restore.
    pub spirit: u16,
    /// Critical and echo chance, status resistance, stealing, Guard.
    pub luck: u16,
}

impl Attributes {
    /// The value of `attribute`.
    #[must_use]
    pub fn of(&self, attribute: crate::action::Attribute) -> u16 {
        use crate::action::Attribute as A;
        match attribute {
            A::Strength => self.strength,
            A::Dexterity => self.dexterity,
            A::Agility => self.agility,
            A::Vitality => self.vitality,
            A::Magic => self.magic,
            A::Spirit => self.spirit,
            A::Luck => self.luck,
        }
    }
}

/// What equipped gear adds to a combatant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Equipment {
    /// The weapon's Attack: weighs six times in a blow's Attack, five in a
    /// spell's ([`Stats::attack`], [`Stats::magic_attack`]).
    pub weapon_attack: u16,
    /// Base hit chance of physical attacks, in percent (`1..=100`; 95 by
    /// default, light weapons higher, heavy ones lower).
    pub weapon_accuracy: u8,
    /// Chance subtracted from physical attacks aimed at the wearer, in
    /// percent (`0..=100`; armor and shields).
    pub evasion: u8,
    /// Added to Vitality to form Defense.
    pub armor_defense: u16,
    /// Added to Spirit to form Magic Defense.
    pub armor_magic_defense: u16,
    /// Extra critical chance, in percentage points.
    pub critical_chance: u8,
    /// Extra critical damage, in basis points on top of the 130% base
    /// (e.g. `1000` makes criticals deal 140%).
    pub critical_damage: u16,
    /// The kind of weapon in hand: its size multipliers.
    pub weapon: crate::size::WeaponKind,
    /// The element of the weapon or ammunition in hand: the attack and the
    /// plain blows strike with it.
    pub element: Option<crate::element::Element>,
    /// A shield in the other hand (shield skills need one).
    pub shield: bool,
    /// Physical damage added by the mastery of the weapon in hand, percent.
    pub damage_percent: u8,
    /// Share of the target's Defense a physical blow ignores, percent (a
    /// mace crushes armor, a crossbow bolt pierces it).
    pub ignore_defense: u8,
    /// Points added to the chance of the statuses its user causes (a
    /// blowpipe's toxins).
    pub status_chance: u8,
}

impl Default for Equipment {
    fn default() -> Self {
        Self {
            weapon_attack: 0,
            weapon_accuracy: DEFAULT_WEAPON_ACCURACY,
            evasion: 0,
            armor_defense: 0,
            armor_magic_defense: 0,
            critical_chance: 0,
            critical_damage: 0,
            weapon: crate::size::WeaponKind::Unarmed,
            element: None,
            shield: false,
            damage_percent: 0,
            ignore_defense: 0,
            status_chance: 0,
        }
    }
}

/// Everything about a combatant that the damage and ATB formulas read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Stats {
    /// Level, `1..=99`. Enters the damage formulas.
    pub level: u8,
    /// Maximum HP, `1..=999_999` (a class's curve raised by Vitality, see
    /// [`max_from_toughness`]).
    pub max_hp: u32,
    /// Maximum MP, `1..=65_535` (a class's curve raised by Spirit).
    pub max_mp: u16,
    /// Primary attributes.
    pub attributes: Attributes,
    /// Equipped gear.
    #[serde(default)]
    pub equipment: Equipment,
}

/// How much each part weighs in an Attack, in quarters.
struct Weights {
    main: u32,
    second: u32,
    level: u32,
    weapon: u32,
}

/// A blow: main × 2, other × 0.75, level × 4, weapon × 6.
const PHYSICAL: Weights = Weights {
    main: 8,
    second: 3,
    level: 16,
    weapon: 24,
};

/// A spell: Magic × 1.5, Spirit × 0.5, level × 2.5, weapon × 5. A little
/// below a blow's: the Mage ends with both Magic and Spirit at the top.
const MAGICAL: Weights = Weights {
    main: 6,
    second: 2,
    level: 10,
    weapon: 20,
};

/// The Attack by `weights`, rounded down.
fn attack_of(weights: &Weights, main: u16, second: u16, level: u8, weapon: u16) -> u32 {
    (weights.main * u32::from(main)
        + weights.second * u32::from(second)
        + weights.level * u32::from(level)
        + weights.weapon * u32::from(weapon))
        / 4
}

impl Stats {
    /// The Attack of a physical blow: the main attribute × 2, the other
    /// × 0.75, the level × 4 and the weapon × 6 (Strength then Dexterity up
    /// close, Dexterity then Strength from afar: a bow, a crossbow, a
    /// blowpipe). Each point of an action's power adds a tenth of it.
    #[must_use]
    pub fn attack(&self, melee: bool) -> u32 {
        let (main, second) = if melee {
            (self.attributes.strength, self.attributes.dexterity)
        } else {
            (self.attributes.dexterity, self.attributes.strength)
        };
        attack_of(
            &PHYSICAL,
            main,
            second,
            self.level,
            self.equipment.weapon_attack,
        )
    }

    /// Vitality + armor, at most 511.
    #[must_use]
    pub fn defense(&self) -> u16 {
        self.attributes
            .vitality
            .saturating_add(self.equipment.armor_defense)
            .min(MAX_DEFENSE)
    }

    /// The Attack of a spell: Magic × 1.5, Spirit × 0.5, the level × 2.5
    /// and the weapon × 5 (a staff), as [`Stats::attack`] for blows.
    #[must_use]
    pub fn magic_attack(&self) -> u32 {
        attack_of(
            &MAGICAL,
            self.attributes.magic,
            self.attributes.spirit,
            self.level,
            self.equipment.weapon_attack,
        )
    }

    /// Spirit + armor, at most 511.
    #[must_use]
    pub fn magic_defense(&self) -> u16 {
        self.attributes
            .spirit
            .saturating_add(self.equipment.armor_magic_defense)
            .min(MAX_DEFENSE)
    }

    /// The first rule these stats break, if any.
    pub(crate) fn violation(&self) -> Option<String> {
        let a = &self.attributes;
        let attributes = [
            ("strength", a.strength),
            ("dexterity", a.dexterity),
            ("agility", a.agility),
            ("vitality", a.vitality),
            ("magic", a.magic),
            ("spirit", a.spirit),
            ("luck", a.luck),
        ];

        if !(1..=MAX_LEVEL).contains(&self.level) {
            return Some(format!("level must be 1..={MAX_LEVEL}, got {}", self.level));
        }
        if !(1..=MAX_HP).contains(&self.max_hp) {
            return Some(format!("maxHp must be 1..={MAX_HP}, got {}", self.max_hp));
        }
        // MP is the spirit's strength: a being whose max MP reaches 0 dies.
        if self.max_mp == 0 {
            return Some("maxMp must be at least 1".to_owned());
        }
        let gear = &self.equipment;
        if !(1..=100).contains(&gear.weapon_accuracy) {
            let accuracy = gear.weapon_accuracy;
            return Some(format!("weaponAccuracy must be 1..=100, got {accuracy}"));
        }
        if gear.evasion > 100 {
            return Some(format!("evasion must be 0..=100, got {}", gear.evasion));
        }
        attributes
            .iter()
            .find(|(_, value)| !(1..=MAX_ATTRIBUTE).contains(value))
            .map(|(name, value)| format!("{name} must be 1..={MAX_ATTRIBUTE}, got {value}"))
    }
}

/// A class's max HP (or MP) at its level, raised by Vitality (or Spirit):
/// 1.5% more every 4 points (+95% at 255), capped at `cap`.
///
/// Monsters are written with their final numbers; this makes a hero's.
#[must_use]
pub fn max_from_toughness(base: u32, points: u16, cap: u32) -> u32 {
    // 1.5% per 4 points is 3/8 of a percent per point.
    let raised = u64::from(base) * (800 + 3 * u64::from(points)) / 800;
    u32::try_from(raised).unwrap_or(cap).min(cap)
}

/// HP (or MP) an item restores to someone of `points` Vitality (or
/// Spirit): 1.5% more every 5 points.
#[must_use]
pub fn from_item(amount: u64, points: u16) -> u64 {
    amount * (200 + 3 * u64::from(points / 5)) / 200
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::stats;

    #[test]
    fn armor_adds_to_defenses() {
        let mut s = stats(10, 50);
        s.attributes.strength = 30;
        s.attributes.vitality = 20;
        s.attributes.spirit = 25;
        s.equipment.weapon_attack = 12;
        s.equipment.armor_defense = 8;
        s.equipment.armor_magic_defense = 5;

        assert_eq!(s.defense(), 28);
        assert_eq!(s.magic_defense(), 30);
    }

    #[test]
    fn attack_weighs_the_main_attribute_the_other_the_level_and_the_weapon() {
        // A Warrior at level 16, Strength 46, Dexterity 21, a Steel
        // Greatsword (31): 92 + 15.75 + 64 + 186.
        let mut s = stats(16, 50);
        s.attributes.strength = 46;
        s.attributes.dexterity = 21;
        s.equipment.weapon_attack = 31;
        assert_eq!(s.attack(true), 357);
        // From afar the two attributes swap.
        assert_eq!(s.attack(false), (8 * 21 + 3 * 46 + 16 * 16 + 24 * 31) / 4);
        // A spell: Magic × 1.5, Spirit × 0.5, level × 2.5, weapon × 5.
        s.attributes.magic = 40;
        s.attributes.spirit = 20;
        assert_eq!(s.magic_attack(), 60 + 10 + 40 + 155);
    }

    #[test]
    fn defense_never_reaches_immunity() {
        let mut s = stats(10, 50);
        s.attributes.vitality = 255;
        s.equipment.armor_defense = 400;

        assert_eq!(s.defense(), MAX_DEFENSE);
    }

    #[test]
    fn rejects_attributes_out_of_range() {
        let mut s = stats(10, 50);
        s.attributes.luck = 0;

        assert_eq!(s.violation().unwrap(), "luck must be 1..=255, got 0");
    }

    #[test]
    fn toughness_raises_max_hp_by_one_and_a_half_percent_every_4_points() {
        assert_eq!(max_from_toughness(3000, 0, MAX_HP), 3000);
        assert_eq!(max_from_toughness(3000, 40, MAX_HP), 3450);
        assert_eq!(max_from_toughness(3000, 255, MAX_HP), 5868);
        assert_eq!(max_from_toughness(60_000, 255, 65_535), 65_535);
    }

    #[test]
    fn items_restore_one_percent_more_every_5_points() {
        assert_eq!(from_item(500, 4), 500);
        assert_eq!(from_item(500, 100), 650);
        assert_eq!(from_item(500, 255), 882);
    }

    #[test]
    fn rejects_a_level_above_99() {
        let mut s = stats(10, 50);
        s.level = 100;

        assert!(s.violation().unwrap().starts_with("level"));
    }
}
