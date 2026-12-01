//! Levels and experience: a hero's attributes, HP and MP at a level (the
//! class's own curve plus the story's distribution of points, `PLAN.md` §3,
//! Atributos), its gear, and how experience turns into levels.

use std::collections::BTreeMap;

use engine::{Attributes, Equipment, MAX_HP, MAX_MP, Stats, max_from_toughness};

use crate::def::{ClassDef, EquipmentDef, Targets};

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

/// A class's HP at `level` (before Vitality raises it): slow
/// at first and faster later, `low + (high − low) × x^1.5` with `x` the
/// share of the way to level 99.
fn grown(range: [u32; 2], level: u8) -> u32 {
    let [low, high] = range;
    let x = u64::from(level.saturating_sub(1)) * 10_000 / 98;
    let curve = x * x.isqrt() / 100;
    low + u32::try_from(u64::from(high.saturating_sub(low)) * curve / 10_000).unwrap_or(0)
}

/// A class's MP at `level` (before Spirit raises it): the same amount each
/// level, `low + (high − low) × x`. Technics and spells cost their full
/// price from level 1, so MP cannot wait for the late levels the way HP
/// does.
fn grown_evenly(range: [u32; 2], level: u8) -> u32 {
    let [low, high] = range;
    let span = u64::from(high.saturating_sub(low)) * u64::from(level.saturating_sub(1)) / 98;
    low + u32::try_from(span).unwrap_or(0)
}

/// Max HP and MP percent a hero's passives add (Battle Vigor, Discipline…).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatBonus {
    /// Max HP, percent.
    pub hp_percent: u32,
    /// Max MP, percent.
    pub mp_percent: u32,
}

/// Battle stats of a story hero of `class` at `level` wearing `equipment`:
/// the class's curve plus the story's points; HP and MP from the class,
/// raised by Vitality and Spirit and by `bonus`.
#[must_use]
pub fn hero_stats(class: &ClassDef, level: u8, bonus: StatBonus, equipment: Equipment) -> Stats {
    let auto = auto_attributes(class, level);
    let placed = story_points(class, level);
    let values: [u16; 7] = std::array::from_fn(|i| (auto[i] + placed[i]).clamp(1, 255));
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
    let hp = grown(class.hp, level) * (100 + bonus.hp_percent) / 100;
    let mp = grown_evenly(class.mp, level) * (100 + bonus.mp_percent) / 100;
    let max_mp = max_from_toughness(mp.max(1), attributes.spirit, u32::from(MAX_MP));
    Stats {
        level,
        max_hp: max_from_toughness(hp.max(1), attributes.vitality, MAX_HP),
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
    for piece in worn {
        gear.weapon_attack = gear.weapon_attack.saturating_add(piece.attack);
        if let Some(accuracy) = piece.accuracy {
            gear.weapon_accuracy = accuracy;
        }
        gear.critical_chance = gear.critical_chance.saturating_add(piece.critical_chance);
        gear.armor_defense = gear.armor_defense.saturating_add(piece.defense);
        gear.armor_magic_defense = gear.armor_magic_defense.saturating_add(piece.magic_defense);
        gear.evasion = gear.evasion.saturating_add(piece.evasion).min(100);
        if let Some(kind) = piece.weapon {
            gear.weapon = kind;
        }
        if piece.element.is_some() {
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

    fn class() -> ClassDef {
        ClassDef {
            hp: [100, 7400],
            mp: [20, 480],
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
    fn hp_grows_slowly_first_and_reaches_the_class_value() {
        let at = |level| hero_stats(&class(), level, StatBonus::default(), Equipment::default());
        let early = at(15).max_hp;
        assert!((350..900).contains(&early), "{early}");
        let vitality = at(99).attributes.vitality;
        assert_eq!(at(99).max_hp, max_from_toughness(7400, vitality, MAX_HP));
        let bonus = StatBonus {
            hp_percent: 10,
            mp_percent: 0,
        };
        assert_eq!(
            hero_stats(&class(), 99, bonus, Equipment::default()).max_hp,
            max_from_toughness(8140, vitality, MAX_HP)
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
            accuracy: Some(90),
            critical_chance: 2,
            defense,
            magic_defense: 1,
            evasion: 3,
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

        let worn = [piece(12, 0), piece(0, 7), cape];
        let gear = equipment_of(&worn);

        assert_eq!(gear.weapon_attack, 12);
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
            accuracy: None,
            critical_chance: 0,
            defense: 0,
            magic_defense: 0,
            evasion: 0,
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
