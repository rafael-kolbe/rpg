//! The wiki: the game's content (monsters, actions, items, equipment) and its
//! battle rules (statuses, elements). Built from the content the server
//! loaded, so it always matches the game. `GET /api/sandbox/wiki` is the
//! author's, whole; `GET /api/wiki` is a player's: only what the account has
//! come to know ([`world::Known`]).

use std::collections::BTreeMap;

use engine::{
    ActionCategory, ActionDef, ActionId, Ai, Attunement, Element, ItemId, Rarity, StatusKind,
    TargetRule,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use world::def::{NodeKind, Rank, Slot};
use world::{InstanceId, Known, MonsterId, World};

use crate::state::numbers_of_action;

/// Everything the wiki lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Wiki {
    /// Monsters, by level.
    pub monsters: Vec<WikiMonster>,
    /// Every action (attacks, spells, technics, what items do).
    pub actions: Vec<WikiAction>,
    /// Items and the action each performs.
    pub items: BTreeMap<ItemId, WikiItem>,
    /// Weapons and armor.
    pub equipment: Vec<WikiEquipment>,
    /// Every status (battle rules show whole in every wiki).
    pub statuses: Vec<StatusKind>,
    /// Every element and how it stands against the others.
    pub elements: Vec<WikiElement>,
}

/// What a level 1 blow of `element` does to a monster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ElementTaken {
    /// The element; none for a plain (Neutral) blow.
    pub element: Option<Element>,
    /// What it does.
    pub taken: Taken,
}

/// How much of a blow lands ([`engine::element::outcome`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Taken {
    /// This share of the damage, in percent.
    Damage {
        /// Percent of the plain damage.
        percent: u32,
    },
    /// None at all.
    Immune,
    /// Heals it this share of the damage instead.
    Absorbs {
        /// Percent of the plain damage.
        percent: u32,
    },
}

/// What a plain blow and each element at level 1 do to `defense`.
fn damage_taken(defense: Attunement) -> Vec<ElementTaken> {
    let percent = |ratio: engine::element::Ratio| u32::try_from(ratio.of(100)).unwrap_or(u32::MAX);
    std::iter::once(None)
        .chain(Element::ALL.into_iter().map(Some))
        .map(|element| {
            let outcome = element.map_or_else(
                || engine::element::neutral_outcome(defense),
                |kind| {
                    let attack = engine::Elemental {
                        kind,
                        level: engine::ElementLevel::ONE,
                    };
                    engine::element::outcome(attack, defense)
                },
            );
            let taken = match outcome {
                engine::element::Outcome::Damage(ratio) => Taken::Damage {
                    percent: percent(ratio),
                },
                engine::element::Outcome::Immune => Taken::Immune,
                engine::element::Outcome::Absorbed(ratio) => Taken::Absorbs {
                    percent: percent(ratio),
                },
            };
            ElementTaken { element, taken }
        })
        .collect()
}

/// An element of the elemental table ([`engine::element`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiElement {
    /// The element.
    pub element: Element,
    /// Its tier, 1 to 3.
    pub tier: u8,
    /// The element it beats (tier 1 cycle).
    pub beats: Option<Element>,
    /// The element paired with it: each strong against the other.
    pub pair: Option<Element>,
}

/// A monster kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiMonster {
    /// Its id.
    pub id: MonsterId,
    /// Fluent message id of its name.
    pub name: String,
    /// Level.
    pub level: u8,
    /// Max HP.
    pub max_hp: u32,
    /// Max MP.
    pub max_mp: u16,
    /// Strength, Dexterity, Vitality, Magic, Spirit, Luck, by name.
    pub attributes: BTreeMap<String, u16>,
    /// Weapon attack and armor defense, by name (only those it has).
    pub equipment: BTreeMap<String, u16>,
    /// Its basic attack.
    pub attack: ActionId,
    /// Spells and technics it knows.
    pub actions: Vec<ActionId>,
    /// The element it defends with.
    pub element: Attunement,
    /// Its Guild rank, by level.
    pub rank: Rank,
    /// What a plain blow and a level 1 blow of each element do to it.
    pub damage_taken: Vec<ElementTaken>,
    /// Action categories that cannot hurt it (a plain attack).
    pub immune_to: Vec<ActionCategory>,
    /// Statuses that never take hold.
    pub status_immunities: Vec<StatusKind>,
    /// Items it carries for its own use.
    pub items: BTreeMap<ItemId, u16>,
    /// Its script, phase by phase, as written in the content.
    #[ts(type = "unknown")]
    pub ai: serde_json::Value,
    /// Experience for each standing hero.
    pub xp: u32,
    /// Money it drops.
    pub kalds: u32,
    /// What it may drop: items and equipment, each rolled on its own.
    pub loot: Vec<WikiDrop>,
    /// A boss: met in a boss fight.
    pub boss: bool,
    /// Where it is met.
    pub found_in: Vec<InstanceId>,
}

/// An action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiAction {
    /// Its id.
    pub id: ActionId,
    /// Command family.
    pub category: ActionCategory,
    /// Who it can be aimed at.
    pub target: TargetRule,
    /// MP cost.
    pub mp_cost: u16,
    /// Seconds it occupies the action queue, in tenths.
    pub duration_ticks: u16,
    /// A close-range blow.
    pub melee: bool,
    /// Foes a random-target action strikes.
    pub hits: u8,
    /// What it does, as written in the content.
    #[ts(type = "unknown")]
    pub effect: serde_json::Value,
    /// Its second effect, if any.
    #[ts(type = "unknown")]
    pub also: serde_json::Value,
    /// The numbers its description shows ([`crate::ActionInfo::numbers`]).
    pub numbers: BTreeMap<String, u32>,
    /// Who knows it: monster ids.
    pub known_by: Vec<MonsterId>,
}

/// A weapon or an armor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiEquipment {
    /// Its id.
    pub id: String,
    /// Weapon or armor.
    pub slot: Slot,
    /// Classes that can use it.
    pub classes: Vec<String>,
    /// Its numbers by name (attack, defense, accuracy…), the non-zero ones.
    pub stats: BTreeMap<String, u16>,
    /// How rare it is.
    pub rarity: Rarity,
}

/// An item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiItem {
    /// The action it performs.
    pub action: ActionId,
    /// How rare it is.
    pub rarity: Rarity,
}

/// One drop of a monster.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiDrop {
    /// What drops.
    pub kind: DropKind,
    /// Its id (an item or equipment id).
    pub id: String,
    /// Chance, in hundredths of a percent (1 = 0.01%).
    pub chance: u16,
    /// How many come at least.
    pub min: u16,
    /// How many come at most.
    pub max: u16,
    /// How rare the item is.
    pub rarity: Rarity,
}

/// Whether a drop is an item or a piece of equipment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DropKind {
    /// An item.
    Item,
    /// A weapon, armor or accessory.
    Equipment,
}

impl WikiElement {
    fn of(element: Element) -> Self {
        Self {
            element,
            tier: element.tier(),
            beats: element.beats(),
            pair: element.pair(),
        }
    }
}

impl Wiki {
    /// The wiki of the loaded content.
    #[must_use]
    pub fn of(world: &World) -> Self {
        let found = places_of_monsters(world);
        let mut monsters: Vec<WikiMonster> = world
            .map
            .monsters
            .iter()
            .map(|(id, def)| monster_entry(world, id, def, &found))
            .collect();
        monsters.sort_by(|a, b| a.level.cmp(&b.level).then(a.id.cmp(&b.id)));

        let actions = world
            .actions
            .iter()
            .map(|(id, def)| action_entry(world, id, def))
            .collect();
        let equipment = world
            .map
            .equipment
            .iter()
            .map(|(id, def)| WikiEquipment {
                rarity: def.rarity,
                id: id.to_string(),
                slot: def.slot,
                classes: def.classes.iter().map(ToString::to_string).collect(),
                stats: [
                    ("attack", def.attack),
                    ("defense", def.defense),
                    ("magicDefense", def.magic_defense),
                    ("accuracy", def.accuracy.map_or(0, u16::from)),
                    ("criticalChance", u16::from(def.critical_chance)),
                    ("evasion", u16::from(def.evasion)),
                ]
                .into_iter()
                .filter(|&(_, value)| value > 0)
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
            })
            .collect();
        Self {
            monsters,
            actions,
            statuses: StatusKind::ALL.to_vec(),
            elements: Element::ALL.into_iter().map(WikiElement::of).collect(),
            items: world
                .items
                .iter()
                .map(|(id, item)| {
                    let entry = WikiItem {
                        action: item.action.clone(),
                        rarity: item.rarity,
                    };
                    (id.clone(), entry)
                })
                .collect(),
            equipment,
        }
    }
}

impl Wiki {
    /// A player's wiki: the monsters fought, the items and equipment held or
    /// seen in a shop, the actions the party knew and those of the monsters
    /// and items listed. The battle rules show whole.
    #[must_use]
    pub fn known_to(world: &World, known: &Known) -> Self {
        let mut wiki = Self::of(world);
        wiki.monsters.retain(|m| known.monsters.contains(&m.id));
        wiki.items.retain(|item, _| known.items.contains(item));
        wiki.equipment
            .retain(|e| known.equipment.iter().any(|id| id.as_str() == e.id));
        let shown: std::collections::BTreeSet<&ActionId> = known
            .actions
            .iter()
            .chain(wiki.items.values().map(|item| &item.action))
            .chain(
                wiki.monsters
                    .iter()
                    .flat_map(|m| std::iter::once(&m.attack).chain(&m.actions)),
            )
            .collect();
        let shown: std::collections::BTreeSet<ActionId> = shown.into_iter().cloned().collect();
        wiki.actions.retain(|a| shown.contains(&a.id));
        for action in &mut wiki.actions {
            action.known_by.retain(|m| known.monsters.contains(m));
        }
        wiki
    }
}

/// A monster's drops, most likely first.
fn loot_of(world: &World, def: &world::def::MonsterDef) -> Vec<WikiDrop> {
    let items = def.drops.iter().map(|d| WikiDrop {
        kind: DropKind::Item,
        id: d.item.to_string(),
        chance: d.chance.basis_points(),
        min: d.count.0,
        max: d.count.1,
        rarity: world
            .items
            .get(&d.item)
            .map_or_else(Rarity::default, |i| i.rarity),
    });
    let equipment = def.equipment_drops.iter().map(|d| WikiDrop {
        kind: DropKind::Equipment,
        id: d.id.to_string(),
        chance: d.chance.basis_points(),
        min: d.count.0,
        max: d.count.1,
        rarity: world
            .map
            .equipment
            .get(&d.id)
            .map_or_else(Rarity::default, |e| e.rarity),
    });
    let mut loot: Vec<WikiDrop> = items.chain(equipment).collect();
    loot.sort_by_key(|drop| std::cmp::Reverse(drop.chance));
    loot
}

/// A monster's entry.
fn monster_entry(
    world: &World,
    id: &MonsterId,
    def: &world::def::MonsterDef,
    found: &BTreeMap<MonsterId, (Vec<InstanceId>, bool)>,
) -> WikiMonster {
    let setup = &def.battle;
    let attributes = &setup.stats.attributes;
    let gear = &setup.stats.equipment;
    let (places, boss) = found.get(id).cloned().unwrap_or_default();
    WikiMonster {
        id: id.clone(),
        name: setup.name.clone(),
        level: setup.stats.level,
        max_hp: setup.stats.max_hp,
        max_mp: setup.stats.max_mp,
        attributes: BTreeMap::from([
            ("strength".to_owned(), attributes.strength),
            ("dexterity".to_owned(), attributes.dexterity),
            ("vitality".to_owned(), attributes.vitality),
            ("magic".to_owned(), attributes.magic),
            ("spirit".to_owned(), attributes.spirit),
            ("luck".to_owned(), attributes.luck),
        ]),
        equipment: [
            ("weaponAttack", gear.weapon_attack),
            ("armorDefense", gear.armor_defense),
            ("armorMagicDefense", gear.armor_magic_defense),
        ]
        .into_iter()
        .filter(|&(_, value)| value > 0)
        .map(|(name, value)| (name.to_owned(), value))
        .collect(),
        attack: setup.attack.clone(),
        actions: setup.actions.clone(),
        element: setup.element,
        rank: Rank::of_level(setup.stats.level),
        damage_taken: damage_taken(setup.element),
        immune_to: setup.immune_to.clone(),
        status_immunities: setup.status_immunities.clone(),
        items: setup.items.clone(),
        ai: match &setup.ai {
            Some(Ai::Script(profile)) => serde_json::to_value(profile).unwrap_or_default(),
            _ => serde_json::Value::Null,
        },
        xp: def.xp,
        kalds: def.kalds,
        loot: loot_of(world, def),
        boss,
        found_in: places,
    }
}

fn action_entry(world: &World, id: &ActionId, def: &ActionDef) -> WikiAction {
    WikiAction {
        id: id.clone(),
        category: def.category,
        target: def.target,
        mp_cost: def.mp_cost,
        duration_ticks: def.duration_ticks,
        melee: def.melee,
        hits: def.hits,
        effect: serde_json::to_value(&def.effect).unwrap_or_default(),
        also: def
            .also
            .as_deref()
            .and_then(|also| serde_json::to_value(also).ok())
            .unwrap_or_default(),
        numbers: numbers_of_action(def),
        known_by: world
            .map
            .monsters
            .iter()
            .filter(|(_, monster)| {
                monster.battle.attack == *id || monster.battle.actions.contains(id)
            })
            .map(|(monster, _)| monster.clone())
            .collect(),
    }
}

/// Where each monster is met (encounters on trails, fixed fights, scenes),
/// and whether one of those fights is a boss fight.
fn places_of_monsters(world: &World) -> BTreeMap<MonsterId, (Vec<InstanceId>, bool)> {
    let mut found: BTreeMap<MonsterId, (Vec<InstanceId>, bool)> = BTreeMap::new();
    let mut note = |monster: &MonsterId, instance: &InstanceId, boss: bool| {
        let entry = found.entry(monster.clone()).or_default();
        if !entry.0.contains(instance) {
            entry.0.push(instance.clone());
        }
        entry.1 |= boss;
    };
    for (instance_id, instance) in &world.map.instances {
        for trail in &instance.trails {
            for group in &trail.encounters {
                for monster in &group.monsters {
                    note(monster, instance_id, false);
                }
            }
        }
        for node in instance.nodes.values() {
            if let NodeKind::Battle { monsters, boss, .. } = &node.kind {
                for monster in monsters {
                    note(monster, instance_id, *boss);
                }
            }
        }
    }
    found
}
