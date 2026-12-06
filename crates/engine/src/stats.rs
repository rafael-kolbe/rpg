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
pub const DEFAULT_WEAPON_ACCURACY: u8 = 95;

/// Primary attributes, each in `1..=255`.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Attributes {
    /// Close-range power (the main attribute of a blow up close), and the
    /// strength of a critical hit.
    pub strength: u16,
    /// Accuracy, and long-range power (the main attribute of a blow from
    /// afar).
    pub dexterity: u16,
    /// ATB speed and evasion.
    pub agility: u16,
    /// Physical toughness (half of it goes into Defense), max HP and the HP
    /// items restore.
    pub vitality: u16,
    /// Magic Attack, healing power, the strength of an echo, and the second
    /// attribute of an elemental basic attack.
    pub magic: u16,
    /// Magical toughness (half of it goes into Magic Defense), max MP and the
    /// MP items restore.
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

    /// The seven values, Strength to Luck.
    #[must_use]
    pub fn values(&self) -> [u16; 7] {
        [
            self.strength,
            self.dexterity,
            self.agility,
            self.vitality,
            self.magic,
            self.spirit,
            self.luck,
        ]
    }

    /// From the seven values, Strength to Luck.
    #[must_use]
    pub fn from_values(v: [u16; 7]) -> Self {
        Self {
            strength: v[0],
            dexterity: v[1],
            agility: v[2],
            vitality: v[3],
            magic: v[4],
            spirit: v[5],
            luck: v[6],
        }
    }
}

/// What equipped gear adds to a combatant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Equipment {
    /// The weapon's Attack (Atk): what it adds to a neutral blow and a
    /// technic ([`Stats::attack`]).
    pub weapon_attack: u16,
    /// The weapon's Magic Attack (M.Atk): what it adds to a spell
    /// ([`Stats::magic_attack`]) and to an elemental basic attack
    /// ([`Stats::elemental_attack`]).
    pub weapon_magic_attack: u16,
    /// Base hit chance of physical attacks, in percent (`1..=100`; 95 by
    /// default, light weapons higher, heavy ones lower).
    pub weapon_accuracy: u8,
    /// Chance subtracted from physical attacks aimed at the wearer, in
    /// percent (`0..=100`; armor and shields).
    pub evasion: u8,
    /// Twice this joins half the Vitality to form Defense.
    pub armor_defense: u16,
    /// Twice this joins half the Spirit to form Magic Defense.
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
            weapon_magic_attack: 0,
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
    /// Maximum HP, `1..=999_999` (a hero's from its class, its level and
    /// its Vitality).
    pub max_hp: u32,
    /// Maximum MP, `1..=65_535` (a hero's from its class, its level and its
    /// Spirit).
    pub max_mp: u16,
    /// Primary attributes.
    pub attributes: Attributes,
    /// Equipped gear.
    #[serde(default)]
    pub equipment: Equipment,
}

/// How much each part weighs in an Attack, in hundredths (`PLAN.md`,
/// Attack): about 10% from the level, 35–40% from the attributes and
/// 50–55% from the weapon, for a common weapon halfway through its band.
struct Weights {
    main: u32,
    second: u32,
    level: u32,
    weapon: u32,
}

/// A blow: main × 2.3, second × 0.86, level × 1.95, weapon × 2.6.
const PHYSICAL: Weights = Weights {
    main: 230,
    second: 86,
    level: 195,
    weapon: 260,
};

/// A spell: Magic × 1.08, Spirit × 0.5, level × 1.2, the weapon's M.Atk ×
/// 1.35. About 0.56 of a blow's with a weapon of the same band: spells make
/// up for it with more Power.
const MAGICAL: Weights = Weights {
    main: 108,
    second: 50,
    level: 120,
    weapon: 135,
};

/// The Attack by `weights`, rounded down.
fn attack_of(weights: &Weights, main: u16, second: u16, level: u8, weapon: u16) -> u32 {
    (weights.main * u32::from(main)
        + weights.second * u32::from(second)
        + weights.level * u32::from(level)
        + weights.weapon * u32::from(weapon))
        / 100
}

/// Half of a toughness attribute and twice the armor, at most 511.
fn toughness(attribute: u16, armor: u16) -> u16 {
    (attribute / 2)
        .saturating_add(armor.saturating_mul(2))
        .min(MAX_DEFENSE)
}

impl Stats {
    /// The Attack of a neutral blow or a technic: the main attribute
    /// (Strength up close, Dexterity from afar: a bow, a crossbow, a
    /// blowpipe), the other one, the level and the weapon's Atk. Each point
    /// of an action's power adds a tenth of it.
    #[must_use]
    pub fn attack(&self, melee: bool) -> u32 {
        let (main, second) = self.blow_attributes(melee);
        attack_of(
            &PHYSICAL,
            main,
            second,
            self.level,
            self.equipment.weapon_attack,
        )
    }

    /// The Attack of a basic attack that strikes with an element (an
    /// enchanted weapon, elemental ammunition, a chakra): a blow's, with
    /// Magic in place of the second attribute and the weapon's M.Atk in
    /// place of its Atk.
    #[must_use]
    pub fn elemental_attack(&self, melee: bool) -> u32 {
        let (main, _) = self.blow_attributes(melee);
        attack_of(
            &PHYSICAL,
            main,
            self.attributes.magic,
            self.level,
            self.equipment.weapon_magic_attack,
        )
    }

    /// A blow's main attribute and its second: Strength then Dexterity up
    /// close, the other way from afar.
    fn blow_attributes(&self, melee: bool) -> (u16, u16) {
        if melee {
            (self.attributes.strength, self.attributes.dexterity)
        } else {
            (self.attributes.dexterity, self.attributes.strength)
        }
    }

    /// Half the Vitality and twice the armor, at most 511.
    #[must_use]
    pub fn defense(&self) -> u16 {
        toughness(self.attributes.vitality, self.equipment.armor_defense)
    }

    /// The Attack of a spell: Magic, Spirit, the level and the weapon's
    /// M.Atk, as [`Stats::attack`] for blows.
    #[must_use]
    pub fn magic_attack(&self) -> u32 {
        attack_of(
            &MAGICAL,
            self.attributes.magic,
            self.attributes.spirit,
            self.level,
            self.equipment.weapon_magic_attack,
        )
    }

    /// Half the Spirit and twice the armor's, at most 511.
    #[must_use]
    pub fn magic_defense(&self) -> u16 {
        toughness(self.attributes.spirit, self.equipment.armor_magic_defense)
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
    fn defense_is_half_the_toughness_and_twice_the_armor() {
        let mut s = stats(10, 50);
        s.attributes.vitality = 21;
        s.attributes.spirit = 25;
        s.equipment.armor_defense = 8;
        s.equipment.armor_magic_defense = 5;

        assert_eq!(s.defense(), 10 + 16);
        assert_eq!(s.magic_defense(), 12 + 10);
    }

    #[test]
    fn attack_weighs_the_main_attribute_the_other_the_level_and_the_weapon() {
        // A Warrior at level 16, Strength 46, Dexterity 21, a sword of 85
        // Atk: 105.8 + 18.06 + 31.2 + 221.
        let mut s = stats(16, 50);
        s.attributes.strength = 46;
        s.attributes.dexterity = 21;
        s.equipment.weapon_attack = 85;
        assert_eq!(s.attack(true), 376);
        // From afar the two attributes swap.
        assert_eq!(
            s.attack(false),
            (230 * 21 + 86 * 46 + 195 * 16 + 260 * 85) / 100
        );
    }

    #[test]
    fn a_spell_weighs_magic_spirit_the_level_and_the_weapon_s_magic_attack() {
        let mut s = stats(16, 50);
        s.attributes.magic = 46;
        s.attributes.spirit = 45;
        s.equipment.weapon_attack = 34;
        s.equipment.weapon_magic_attack = 85;
        // 49.68 + 22.5 + 19.2 + 114.75: the Atk plays no part.
        assert_eq!(s.magic_attack(), 206);
    }

    #[test]
    fn an_elemental_basic_attack_swaps_in_magic_and_the_magic_attack() {
        let mut s = stats(16, 50);
        s.attributes.strength = 46;
        s.attributes.dexterity = 21;
        s.attributes.magic = 13;
        s.equipment.weapon_attack = 85;
        s.equipment.weapon_magic_attack = 120;
        assert_eq!(
            s.elemental_attack(true),
            (230 * 46 + 86 * 13 + 195 * 16 + 260 * 120) / 100
        );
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
