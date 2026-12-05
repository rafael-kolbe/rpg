//! Levels and experience: a hero's attributes, HP and MP at a level (the
//! class's own curve plus the story's distribution of points, `PLAN.md` §3,
//! Atributos; HP and MP from the class, the level and Vitality or Spirit),
//! its gear, and how experience turns into levels.

use std::collections::BTreeMap;

use engine::{Attributes, Equipment, MAX_HP, MAX_MP, Stats};

use crate::def::{ClassDef, EquipmentDef, Pool, Targets};

/// Highest level.
pub const MAX_LEVEL: u8 = 99;

/// Experience needed to go from `level` to the next: `12 × level³`. Steep
/// on purpose: early levels come fast, later ones take the world's
/// tougher places (`STORY.md`, Mecânicas que a história pede).
#[must_use]
pub fn xp_to_next(level: u8) -> u32 {
    12 * u32::from(level).pow(3)
}

/// Experience gathered in all: every level up to `level` plus `xp` toward
/// the next.
#[must_use]
pub fn total_xp(level: u8, xp: u32) -> u32 {
    (1..level).map(xp_to_next).sum::<u32>().saturating_add(xp)
}

/// Attribute points reaching `level` gives: the same for every level of a
/// band of ten, `15 × band + 8` (8 a level up to 10, 23 up to 20 … 143 in
/// the 90s), about 7 400 in all.
#[must_use]
pub fn points_for_level(level: u8) -> u32 {
    if level < 2 {
        0
    } else {
        15 * u32::from((level - 1) / 10) + 8
    }
}

/// Points to raise an attribute from `value` to `value + 1`: one more every
/// 10, so maxing one costs far more than a little in each.
#[must_use]
pub fn raise_cost(value: u16) -> u32 {
    1 + u32::from(value / 10)
}

/// A class's own share of an attribute at `level`: a tenth of its level-99
/// value at level 1, growing evenly to it.
fn auto_value(target: u16, level: u8) -> u16 {
    let start = (target / 10).max(1);
    let grown = u32::from(target.saturating_sub(start)) * u32::from(level.saturating_sub(1)) / 98;
    start + u16::try_from(grown).unwrap_or(0)
}

/// What the class gives on its own at `level`.
#[must_use]
pub fn auto_attributes(class: &ClassDef, level: u8) -> [u16; 7] {
    class.curve.values().map(|target| auto_value(target, level))
}

/// The points a story hero (or one that grows like the story) has placed by
/// `level`, attribute by attribute: each level's points go, one at a time,
/// to the attribute furthest behind its share of the story's goal, while
/// they pay for it.
#[must_use]
pub fn story_points(class: &ClassDef, level: u8) -> [u16; 7] {
    let goal = class.story.values();
    let curve = class.curve.values();
    let need: [u16; 7] = std::array::from_fn(|i| goal[i].saturating_sub(curve[i]));
    let mut placed = [0u16; 7];
    let mut pool = 0u32;
    for at in 2..=level.min(MAX_LEVEL) {
        pool += points_for_level(at);
        let base = curve.map(|target| auto_value(target, at));
        loop {
            let behind = (0..7)
                .filter(|&i| placed[i] < need[i])
                .min_by_key(|&i| (u32::from(placed[i]) * 1000 / u32::from(need[i]), i));
            let Some(i) = behind else {
                break;
            };
            let cost = raise_cost(base[i] + placed[i]);
            if cost > pool {
                break;
            }
            pool -= cost;
            placed[i] += 1;
        }
    }
    placed
}

/// The power of the level in the HP and MP curves: a little steeper than
/// even, so the late levels add more than the early ones.
const LEVEL_EXPONENT: f64 = 1.385;
/// What a point of Vitality is worth in max HP, before the class's
/// multiplier.
const HP_PER_VITALITY: f64 = 20.0;
/// What a point of Spirit is worth in max MP, before the class's multiplier.
const MP_PER_SPIRIT: f64 = 2.0;

/// A class's max HP or MP at `level` with `points` of Vitality or Spirit
/// worth `weight` each: `base + level × levelⁿ + points × weight ×
/// multiplier` (`PLAN.md`, HP e MP).
fn max_of(pool: Pool, level: u8, points: u16, weight: f64) -> u32 {
    let curve = f64::from(level).powf(LEVEL_EXPONENT);
    utils::numbers::round_to_u32(
        pool.base.value()
            + pool.level.value() * curve
            + f64::from(points) * weight * pool.multiplier.value(),
    )
}

/// Max HP and MP percent a hero's passives and gear add (Battle Vigor,
/// Discipline…), and the attributes its gear adds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    /// Max HP, percent.
    pub hp_percent: u32,
    /// Max MP, percent.
    pub mp_percent: u32,
    /// Attributes the gear adds, Strength to Luck (a dagger's Agility).
    pub attributes: [u16; 7],
}

/// Battle stats of a story hero of `class` at `level` wearing `equipment`:
/// the class's curve plus the story's points; HP and MP from the class,
/// raised by Vitality and Spirit and by `bonus`.
#[must_use]
pub fn hero_stats(class: &ClassDef, level: u8, bonus: StatBonus, equipment: Equipment) -> Stats {
    let auto = auto_attributes(class, level);
    let placed = story_points(class, level);
    let values: [u16; 7] = std::array::from_fn(|i| {
        (auto[i] + placed[i])
            .saturating_add(bonus.attributes[i])
            .clamp(1, 255)
    });
    let Targets {
        strength,
        dexterity,
        agility,
        vitality,
        magic,
        spirit,
        luck,
    } = Targets::from_values(values);
    let attributes = Attributes {
        strength,
        dexterity,
        agility,
        vitality,
        magic,
        spirit,
        luck,
    };
    let raised = |max: u32, percent: u32| {
        u32::try_from(u64::from(max) * u64::from(100 + percent) / 100).unwrap_or(u32::MAX)
    };
    let hp = max_of(class.hp, level, attributes.vitality, HP_PER_VITALITY);
    let mp = max_of(class.mp, level, attributes.spirit, MP_PER_SPIRIT);
    let max_mp = raised(mp, bonus.mp_percent).clamp(1, u32::from(MAX_MP));
    Stats {
        level,
        max_hp: raised(hp, bonus.hp_percent).clamp(1, MAX_HP),
        max_mp: u16::try_from(max_mp).unwrap_or(MAX_MP),
        attributes,
        equipment,
    }
}

/// What the worn pieces add, combined into the engine's gear: the weapon's
/// kind and element, a shield.
#[must_use]
pub fn equipment_of<'a>(worn: impl IntoIterator<Item = &'a EquipmentDef>) -> Equipment {
    let mut gear = Equipment::default();
    let mut armed = false;
    for piece in worn {
        // A second weapon (a dagger in the off hand) adds half its Atk and M.Atk;
        // the first one in hand sets the kind, accuracy and element.
        let off_hand = piece.weapon.is_some() && armed;
        armed |= piece.weapon.is_some();
        let half = |value: u16| if off_hand { value / 2 } else { value };
        gear.weapon_attack = gear.weapon_attack.saturating_add(half(piece.attack));
        gear.weapon_magic_attack = gear
            .weapon_magic_attack
            .saturating_add(half(piece.magic_attack));
        if !off_hand && let Some(accuracy) = piece.accuracy {
            gear.weapon_accuracy = accuracy;
        }
        gear.critical_chance = gear.critical_chance.saturating_add(piece.critical_chance);
        gear.armor_defense = gear.armor_defense.saturating_add(piece.defense);
        gear.armor_magic_defense = gear.armor_magic_defense.saturating_add(piece.magic_defense);
        gear.evasion = gear.evasion.saturating_add(piece.evasion).min(100);
        if let Some(kind) = piece.weapon.filter(|_| !off_hand) {
            gear.weapon = kind;
        }
        if piece.element.is_some() && !off_hand {
            gear.element = piece.element;
        }
        gear.shield |= piece.shield.is_some();
    }
    // What the kind of weapon in hand does that others do not.
    let signature = gear.weapon.signature();
    gear.critical_chance = gear
        .critical_chance
        .saturating_add(signature.critical_chance);
    gear.critical_damage = gear
        .critical_damage
        .saturating_add(signature.critical_damage);
    gear.ignore_defense = signature.ignore_defense;
    gear.status_chance = signature.status_chance;
    gear
}

/// Extra damage by element the worn pieces give, added up.
#[must_use]
pub fn element_boost_of<'a>(
    worn: impl IntoIterator<Item = &'a EquipmentDef>,
) -> BTreeMap<engine::Element, u8> {
    let mut boost = BTreeMap::new();
    for piece in worn {
        for (&element, &percent) in &piece.element_boost {
            let total: &mut u8 = boost.entry(element).or_insert(0);
            *total = total.saturating_add(percent);
        }
    }
    boost
}

/// Adds `xp` to a hero at `level` with `progress` experience toward the next
/// level. Returns the new level and progress; experience stops at
/// [`MAX_LEVEL`].
#[must_use]
pub fn add_xp(level: u8, progress: u32, xp: u32) -> (u8, u32) {
    let (mut level, mut progress) = (level, progress.saturating_add(xp));
    while level < MAX_LEVEL && progress >= xp_to_next(level) {
        progress -= xp_to_next(level);
        level += 1;
    }
    if level == MAX_LEVEL {
        progress = 0;
    }
    (level, progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_xp_counts_every_level_before_the_current_one() {
        assert_eq!(total_xp(1, 5), 5);
        assert_eq!(total_xp(3, 10), xp_to_next(1) + xp_to_next(2) + 10);
    }
    use engine::ActionId;

    fn targets(v: [u16; 7]) -> Targets {
        Targets::from_values(v)
    }

    fn pool(base: f64, level: f64, multiplier: f64) -> Pool {
        let number = |n: f64| crate::def::Hundredths::try_from(n).unwrap();
        Pool {
            base: number(base),
            level: number(level),
            multiplier: number(multiplier),
        }
    }

    fn class() -> ClassDef {
        ClassDef {
            hp: pool(264.0, 10.25, 1.55),
            mp: pool(10.0, 0.91, 1.0),
            curve: targets([100, 75, 75, 100, 40, 50, 60]),
            story: targets([255, 98, 165, 255, 67, 76, 84]),
            ranged: false,
            attack: ActionId::new("attack"),
            build: Vec::new(),
            gambits: Vec::new(),
            gear: crate::def::ClassGear::default(),
        }
    }

    #[test]
    fn the_next_level_costs_twelve_times_the_level_cubed() {
        assert_eq!(xp_to_next(1), 12);
        assert_eq!(xp_to_next(10), 12_000);
        assert_eq!(xp_to_next(98), 11_294_304);
    }

    #[test]
    fn points_are_even_within_a_band_of_ten_levels() {
        assert_eq!(points_for_level(1), 0);
        assert_eq!(points_for_level(2), 8);
        assert_eq!(points_for_level(10), 8);
        assert_eq!(points_for_level(11), 23);
        assert_eq!(points_for_level(99), 143);
        assert_eq!((2..=99).map(points_for_level).sum::<u32>(), 7399);
    }

    #[test]
    fn raising_costs_one_more_every_10_points() {
        assert_eq!(raise_cost(9), 1);
        assert_eq!(raise_cost(10), 2);
        assert_eq!(raise_cost(254), 26);
    }

    #[test]
    fn the_class_curve_grows_from_a_tenth_to_its_goal() {
        assert_eq!(auto_attributes(&class(), 1)[0], 10);
        assert_eq!(
            auto_attributes(&class(), 99),
            [100, 75, 75, 100, 40, 50, 60]
        );
    }

    #[test]
    fn the_story_points_reach_the_story_build_at_99() {
        let at_99 = story_points(&class(), 99);
        let auto = auto_attributes(&class(), 99);
        let total: [u16; 7] = std::array::from_fn(|i| at_99[i] + auto[i]);
        let goal = class().story.values();
        for (got, want) in total.iter().zip(goal) {
            assert!(got.abs_diff(want) <= 8, "{total:?} against {goal:?}");
        }
    }

    #[test]
    fn hp_and_mp_grow_with_the_level_and_the_toughness_attribute() {
        let at = |level| hero_stats(&class(), level, StatBonus::default(), Equipment::default());
        // Level 50, Vitality 142: 264 + 10.25 × 50^1.385 + 142 × 20 × 1.55.
        let fifty = at(50);
        assert_eq!(fifty.attributes.vitality, 142);
        assert_eq!(fifty.max_hp, 6977);
        // Level 99, Vitality 255, Spirit 76: 10 + 0.91 × 99^1.385 + 152.
        let top = at(99);
        assert_eq!(top.max_hp, 14_121);
        assert_eq!(top.attributes.spirit, 76);
        assert_eq!(top.max_mp, 690);
        let bonus = StatBonus {
            hp_percent: 10,
            ..StatBonus::default()
        };
        assert_eq!(
            hero_stats(&class(), 99, bonus, Equipment::default()).max_hp,
            14_121 * 110 / 100
        );
    }

    #[test]
    fn experience_can_cross_several_levels_at_once() {
        assert_eq!(add_xp(1, 5, 5), (1, 10));
        assert_eq!(add_xp(1, 10, 2), (2, 0));
        assert_eq!(add_xp(1, 0, 12 + 96 + 5), (3, 5));
        assert_eq!(add_xp(98, 0, u32::MAX), (99, 0));
    }

    #[test]
    fn weapon_armor_and_accessory_add_up() {
        let piece = |attack, defense| EquipmentDef {
            slot: crate::def::Slot::RightHand,
            level: 1,
            price: 0,
            armor: None,
            attack,
            magic_attack: attack / 5,
            accuracy: Some(90),
            critical_chance: 2,
            defense,
            magic_defense: 1,
            evasion: 3,
            bonus: crate::def::GearBonus::default(),
            element_boost: BTreeMap::new(),
            rarity: engine::Rarity::Common,
            weapon: Some(engine::WeaponKind::Sword),
            element: None,
            shield: None,
        };
        let cape = EquipmentDef {
            element_boost: BTreeMap::from([(engine::Element::Lightning, 20)]),
            weapon: None,
            ..piece(0, 0)
        };

        let armor = EquipmentDef {
            weapon: None,
            ..piece(0, 7)
        };
        let worn = [piece(12, 0), armor, cape];
        let gear = equipment_of(&worn);

        assert_eq!(gear.weapon_attack, 12);
        assert_eq!(gear.weapon_magic_attack, 2);
        assert_eq!(gear.armor_defense, 7);
        assert_eq!(gear.weapon_accuracy, 90);
        assert_eq!(gear.evasion, 9);
        assert_eq!(gear.weapon, engine::WeaponKind::Sword);
        // Three pieces with 2% each, and the sword's own 5%.
        assert_eq!(gear.critical_chance, 2 * 3 + 5);
        assert_eq!(
            element_boost_of(&worn),
            BTreeMap::from([(engine::Element::Lightning, 20)])
        );
    }

    #[test]
    fn the_kind_of_weapon_in_hand_brings_its_signature() {
        let weapon = |kind| EquipmentDef {
            slot: crate::def::Slot::RightHand,
            level: 1,
            price: 0,
            armor: None,
            attack: 10,
            magic_attack: 2,
            accuracy: None,
            critical_chance: 0,
            defense: 0,
            magic_defense: 0,
            evasion: 0,
            bonus: crate::def::GearBonus::default(),
            element_boost: BTreeMap::new(),
            rarity: engine::Rarity::Common,
            weapon: Some(kind),
            element: None,
            shield: None,
        };
        let gear = |kind| equipment_of(&[weapon(kind)]);
        assert_eq!(gear(engine::WeaponKind::Mace).ignore_defense, 30);
        assert_eq!(gear(engine::WeaponKind::Axe).critical_damage, 5_000);
        assert_eq!(gear(engine::WeaponKind::Dagger).critical_chance, 15);
        assert_eq!(gear(engine::WeaponKind::Blowpipe).status_chance, 15);
        assert_eq!(gear(engine::WeaponKind::Greatsword).critical_chance, 0);
    }
}
