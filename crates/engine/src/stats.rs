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
/// Highest Defense / Magic Defense. 512 would mean immunity in the damage
/// formula, so it is never reachable.
pub(crate) const MAX_DEFENSE: u16 = 511;
/// Weapon accuracy when the equipment does not say otherwise.
pub(crate) const DEFAULT_WEAPON_ACCURACY: u8 = 95;

/// Primary attributes, each in `1..=255`.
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
    /// Added to Strength to form Attack.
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

impl Stats {
    /// The attribute behind a physical blow plus the weapon: Strength up
    /// close, Dexterity from afar (a bow, a crossbow, a blowpipe).
    #[must_use]
    pub fn attack(&self, melee: bool) -> u16 {
        let power = if melee {
            self.attributes.strength
        } else {
            self.attributes.dexterity
        };
        power.saturating_add(self.equipment.weapon_attack)
    }

    /// Vitality + armor, at most 511.
    #[must_use]
    pub fn defense(&self) -> u16 {
        self.attributes
            .vitality
            .saturating_add(self.equipment.armor_defense)
            .min(MAX_DEFENSE)
    }

    /// Magic.
    #[must_use]
    pub fn magic_attack(&self) -> u16 {
        self.attributes.magic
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
/// Spirit): 1% more every 5 points.
pub(crate) fn from_item(amount: u64, points: u16) -> u64 {
    amount * (100 + u64::from(points / 5)) / 100
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::stats;

    #[test]
    fn derived_stats_add_equipment_to_attributes() {
        let mut s = stats(10, 50);
        s.attributes.strength = 30;
        s.attributes.vitality = 20;
        s.attributes.spirit = 25;
        s.equipment.weapon_attack = 12;
        s.equipment.armor_defense = 8;
        s.equipment.armor_magic_defense = 5;

        assert_eq!(s.attack(true), 42);
        s.attributes.dexterity = 20;
        assert_eq!(s.attack(false), 32);
        assert_eq!(s.defense(), 28);
        assert_eq!(s.magic_defense(), 30);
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
        assert_eq!(from_item(500, 100), 600);
        assert_eq!(from_item(500, 255), 755);
    }

    #[test]
    fn rejects_a_level_above_99() {
        let mut s = stats(10, 50);
        s.level = 100;

        assert!(s.violation().unwrap().starts_with("level"));
    }
}
