//! The wiki: the game's content (monsters, actions, items, equipment) and its
//! battle rules (statuses, elements). Built from the content the server
//! loaded, so it always matches the game. `GET /api/sandbox/wiki` is the
//! author's, whole; `GET /api/wiki` is a player's: only what the account has
//! come to know ([`world::Known`]).

use std::collections::BTreeMap;

use engine::{
    ActionCategory, ActionDef, ActionId, Ai, AiProfile, Attunement, Element, ItemId, Rarity,
    StatusKind, TargetRule,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use world::def::{Rank, Slot};
use world::mastery::{self, Budget, SkillKind, Trait, TreeDef};
use world::{ClassId, InstanceId, Known, MonsterId, SkillId, World};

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
    /// Weapons, armor, shields, capes and accessories.
    pub equipment: Vec<WikiEquipment>,
    /// What monsters leave that is only worth selling.
    pub loot: Vec<WikiLoot>,
    /// Every status (battle rules show whole in every wiki).
    pub statuses: Vec<StatusKind>,
    /// Every element and how it stands against the others.
    pub elements: Vec<WikiElement>,
    /// What each element does to each other one, for each defender level.
    pub chart: Vec<AtLevel<ChartRow>>,
    /// Every class and its Mastery Tree (rules: shown whole in every wiki).
    pub classes: Vec<WikiClass>,
    /// Places and what each node holds.
    pub instances: Vec<crate::wiki_instances::WikiInstance>,
}

/// A class and its Mastery Tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiClass {
    /// Its id (name: `class-<id>`).
    pub id: ClassId,
    /// Its paths, in order (name: `ui-wiki-path-<id>`).
    pub paths: Vec<String>,
    /// Its skills.
    pub skills: Vec<WikiSkill>,
    /// What learning everything and maxing the main skills cost.
    pub budget: Budget,
    /// Mastery points a character ends with.
    pub points: u32,
}

/// One skill of a tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiSkill {
    /// Its id (name: `skill-<id>`).
    pub id: SkillId,
    /// Technic, spell or passive.
    pub kind: SkillKind,
    /// Its path.
    pub path: String,
    /// One of the class's main skills.
    pub core: bool,
    /// It heals: its damage steps are healing.
    pub heals: bool,
    /// Where the diagram draws it: column, row.
    pub at: [u8; 2],
    /// What it needs first.
    pub requires: Vec<WikiRequirement>,
    /// Its five levels: the choices each offers.
    pub levels: Vec<Vec<WikiLevelOption>>,
    /// Points each level costs.
    pub costs: Vec<u32>,
    /// The element of its action (a passive's: none), shown even before the
    /// player has seen the action.
    pub element: Option<Element>,
    /// The MP its action costs (a passive's: 0).
    pub mp_cost: u16,
}

/// A skill needed first, at a level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiRequirement {
    /// The skill.
    pub skill: SkillId,
    /// The level it must reach.
    pub level: u8,
}

/// One choice of a level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiLevelOption {
    /// The kind of choice.
    #[serde(rename = "trait")]
    pub pick: Trait,
    /// Its numbers, by name.
    pub numbers: BTreeMap<String, u32>,
}

impl WikiClass {
    fn of(id: &ClassId, tree: &TreeDef, actions: &BTreeMap<ActionId, ActionDef>) -> Self {
        let skills = tree
            .skills
            .iter()
            .map(|(skill_id, skill)| {
                let action = actions.get(&ActionId::new(skill_id.as_str()));
                WikiSkill {
                    id: skill_id.clone(),
                    kind: skill.kind,
                    path: skill.path.clone(),
                    core: skill.core,
                    heals: skill.heals,
                    at: skill.at,
                    requires: skill
                        .requires
                        .iter()
                        .map(|(skill, &level)| WikiRequirement {
                            skill: skill.clone(),
                            level,
                        })
                        .collect(),
                    levels: skill
                        .levels
                        .iter()
                        .map(|options| {
                            options
                                .iter()
                                .map(|o| WikiLevelOption {
                                    pick: o.pick,
                                    numbers: o.numbers.clone(),
                                })
                                .collect()
                        })
                        .collect(),
                    costs: (1..=5)
                        .map(|level| {
                            mastery::cost_to(skill.kind, level)
                                - mastery::cost_to(skill.kind, level - 1)
                        })
                        .collect(),
                    element: action.and_then(|a| a.effect.element()),
                    mp_cost: action.map_or(0, |a| a.mp_cost),
                }
            })
            .collect();
        Self {
            id: id.clone(),
            paths: tree.paths.clone(),
            skills,
            budget: mastery::budget(tree),
            points: mastery::MASTERY_POINTS,
        }
    }
}

/// What a blow of `element` does to a defender.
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

/// What blows do to defenders of one element level ([`engine::element`]):
/// one table per level, as the level of the one struck sets the numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AtLevel<T> {
    /// The defenders' element level, 1 to 4.
    pub level: u8,
    /// What happens at that level.
    pub at: Vec<T>,
}

/// What a plain blow and a blow of each element do to `defense`.
fn damage_taken(defense: Attunement) -> Vec<ElementTaken> {
    neutral_and_elements()
        .map(|element| ElementTaken {
            element,
            taken: taken_by(element, defense),
        })
        .collect()
}

/// Neutral (no element), then every element.
fn neutral_and_elements() -> impl Iterator<Item = Option<Element>> {
    std::iter::once(None).chain(Element::ALL.into_iter().map(Some))
}

/// What a blow of `attack` (none: a plain blow) does to `defense`.
fn taken_by(attack: Option<Element>, defense: Attunement) -> Taken {
    let percent = |ratio: engine::element::Ratio| u32::try_from(ratio.of(100)).unwrap_or(u32::MAX);
    match engine::element::outcome(attack, defense) {
        engine::element::Outcome::Damage(ratio) => Taken::Damage {
            percent: percent(ratio),
        },
        engine::element::Outcome::Immune => Taken::Immune,
        engine::element::Outcome::Absorbed(ratio) => Taken::Absorbs {
            percent: percent(ratio),
        },
    }
}

/// One row of the elemental chart: what a blow of `attack` does to a
/// defender of each element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ChartRow {
    /// The blow's element; none for a plain (Neutral) blow.
    pub attack: Option<Element>,
    /// Against Neutral, then each element, in the order of [`Element::ALL`].
    pub against: Vec<ElementTaken>,
}

/// The whole elemental chart, attack by defense, for each defender level.
fn element_chart() -> Vec<AtLevel<ChartRow>> {
    (1..=4)
        .filter_map(|level| engine::ElementLevel::try_from(level).ok())
        .map(|level| AtLevel {
            level: level.get(),
            at: neutral_and_elements()
                .map(|attack| ChartRow {
                    attack,
                    against: neutral_and_elements()
                        .map(|kind| ElementTaken {
                            element: kind,
                            taken: taken_by(attack, Attunement { kind, level }),
                        })
                        .collect(),
                })
                .collect(),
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
    /// The element it beats: the tier 1 cycle, and for Lava, Ice, Lightning
    /// and Shadow what their tier 1 relative beats.
    pub beats: Option<Element>,
    /// The element paired with it: each strong against the other.
    pub pair: Option<Element>,
    /// The tier 3 element it hits harder than its tier says (a minor
    /// weakness of that one).
    pub undermines: Option<Element>,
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
    /// Fluent message id of a note shown beside its name, to tell it from
    /// another of the same name.
    pub tag: Option<String>,
    /// Level.
    pub level: u8,
    /// Max HP.
    pub max_hp: u32,
    /// Max MP.
    pub max_mp: u16,
    /// Strength, Dexterity, Agility, Vitality, Magic, Spirit, Luck, by name.
    pub attributes: BTreeMap<String, u16>,
    /// Its natural weapon's Atk and M.Atk (claws, fangs, a spell's focus)
    /// and its armor, by name (only those it has).
    pub equipment: BTreeMap<String, u16>,
    /// Its basic attack.
    pub attack: ActionId,
    /// Spells and technics it knows.
    pub actions: Vec<ActionId>,
    /// The element it defends with.
    pub element: Attunement,
    /// Its Guild rank, by level.
    pub rank: Rank,
    /// What a plain blow and a blow of each element do to it, at its level.
    pub damage_taken: Vec<ElementTaken>,
    /// Action categories that cannot hurt it (a plain attack).
    pub immune_to: Vec<ActionCategory>,
    /// Statuses that never take hold.
    pub status_immunities: Vec<StatusKind>,
    /// What it always has in battle (a counterattack, a frenzy).
    pub passives: Vec<engine::Passive>,
    /// Items it carries for its own use.
    pub items: BTreeMap<ItemId, u16>,
    /// Its script, phase by phase; none for a monster without one.
    pub script: Option<AiProfile>,
    /// Experience for each standing hero.
    pub xp: u32,
    /// Money it drops, drawn between the two.
    pub kalds: KaldsRange,
    /// What it may drop: items and equipment, each rolled on its own.
    pub loot: Vec<WikiDrop>,
    /// What kind of foe it is: common, Elite, Miniboss or Boss.
    pub category: engine::MonsterRank,
    /// Where it waits as a rare foe, if it is one.
    pub rare: Option<WikiRare>,
    /// What kind of being it is.
    pub race: Option<engine::Race>,
    /// Its body size.
    pub size: engine::Size,
    /// Where it is met.
    pub found_in: Vec<InstanceId>,
}

/// Where a rare foe is met and when it comes back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiRare {
    /// The place.
    pub instance: InstanceId,
    /// Fluent message ids of the spots' names.
    pub spots: Vec<String>,
    /// Its chance on each arrival, in hundredths of a percent.
    pub chance: u16,
    /// It comes back between these many hours after it falls.
    pub respawn_hours: [u8; 2],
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
    /// The attribute that strengthens it besides its formula's, if any.
    pub secondary: Option<engine::Secondary>,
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
    /// Where it goes.
    pub slot: Slot,
    /// The base level needed to wear it.
    pub level: u8,
    /// What shops ask for it and pay for it.
    pub prices: WikiPrices,
    /// Its kind: the weapon, armor or shield kind (name:
    /// `ui-wiki-kind-<kind>`); none for capes and accessories.
    pub kind: Option<String>,
    /// Classes that can use it.
    pub classes: Vec<String>,
    /// Its numbers by name (attack, defense, accuracy…), the non-zero ones.
    pub stats: BTreeMap<String, i32>,
    /// A weapon's damage against small, medium and large foes, in percent
    /// ([`engine::WeaponKind::sizes`]); none for the rest.
    pub vs_size: Option<[u8; 3]>,
    /// How rare it is.
    pub rarity: Rarity,
    /// What it does in battle (damage against a race, an action set off on
    /// a hit…).
    pub passives: Vec<engine::Passive>,
    /// What it carves from foes of a race.
    pub bounties: Vec<world::view::BountyView>,
    /// The set it belongs to, if any.
    pub set: Option<world::view::SetView>,
}

/// What it costs at a shop and what a shop pays for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiPrices {
    /// What the shops ask (the same in every shop); none when no shop
    /// sells it (it only drops).
    pub buy: Option<u32>,
    /// What any shop pays for one.
    pub sell: u32,
}

impl WikiPrices {
    fn of(world: &World, good: &world::ShopGood) -> Self {
        Self {
            buy: world.shop_price(good),
            sell: world.sale_price(good).unwrap_or(0),
        }
    }
}

/// Kalds from `low` to `high` (what a monster drops).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct KaldsRange {
    /// The least.
    pub low: u32,
    /// The most.
    pub high: u32,
}

/// Loot: only worth selling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiLoot {
    /// Its id (name: `loot-<id>`).
    pub id: String,
    /// What a shop pays for one.
    pub price: u32,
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
    /// What shops ask for it and pay for it.
    pub prices: WikiPrices,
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
    /// Loot, only worth selling.
    Loot,
    /// What a collecting mission asks for: it drops only while the mission
    /// is taken.
    Quest,
}

impl WikiElement {
    fn of(element: Element) -> Self {
        Self {
            element,
            tier: element.tier(),
            beats: element.beats().or_else(|| element.overwhelms()),
            pair: element.pair(),
            undermines: element.undermines(),
        }
    }
}

impl Wiki {
    /// The wiki of the loaded content.
    #[must_use]
    pub fn of(world: &World) -> Self {
        let found = world.places_of_monsters();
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
                level: def.level,
                prices: WikiPrices::of(world, &world::ShopGood::Equipment { id: id.clone() }),
                kind: kind_of(def),
                classes: world
                    .map
                    .classes
                    .iter()
                    .filter(|(_, class)| class.gear.fits(def))
                    .map(|(class, _)| class.to_string())
                    .collect(),
                stats: def.stats(),
                vs_size: def.weapon.map(engine::WeaponKind::sizes),
                passives: def.bonus.passives.clone(),
                bounties: world::view::BountyView::of(&def.bonus),
                set: world::view::SetView::of_piece(world, id),
            })
            .collect();
        Self {
            instances: crate::wiki_instances::instances(world),
            monsters,
            actions,
            statuses: StatusKind::ALL.to_vec(),
            elements: Element::ALL.into_iter().map(WikiElement::of).collect(),
            chart: element_chart(),
            classes: world
                .map
                .trees
                .iter()
                .map(|(id, tree)| WikiClass::of(id, tree, &world.actions))
                .collect(),
            items: world
                .items
                .iter()
                .map(|(id, item)| {
                    let entry = WikiItem {
                        action: item.action.clone(),
                        rarity: item.rarity,
                        prices: WikiPrices::of(world, &world::ShopGood::Item { id: id.clone() }),
                    };
                    (id.clone(), entry)
                })
                .collect(),
            equipment,
            loot: world
                .map
                .loot
                .iter()
                .map(|(id, def)| WikiLoot {
                    id: id.to_string(),
                    price: def.price,
                    rarity: def.rarity,
                })
                .collect(),
        }
    }
}

/// A piece's kind, as its wiki name says it (`sword`, `metal`, `heavy`).
fn kind_of(def: &world::def::EquipmentDef) -> Option<String> {
    let name = |value: serde_json::Value| value.as_str().map(str::to_owned);
    def.weapon
        .and_then(|w| serde_json::to_value(w).ok().and_then(name))
        .or_else(|| {
            def.armor
                .and_then(|a| serde_json::to_value(a).ok().and_then(name))
        })
        .or_else(|| {
            def.shield
                .and_then(|s| serde_json::to_value(s).ok().and_then(name))
        })
}

impl Wiki {
    /// A player's wiki: the monsters fought, the items and equipment held or
    /// seen in a shop, the actions the party knew and those of the monsters
    /// and items listed. The battle rules show whole.
    #[must_use]
    pub fn known_to(
        world: &World,
        known: &Known,
        explored: &std::collections::BTreeSet<world::Position>,
    ) -> Self {
        let mut wiki = Self::of(world);
        crate::wiki_instances::seen(
            &mut wiki.instances,
            explored,
            &known.monsters,
            &known.dialogues,
        );
        wiki.monsters.retain(|m| known.monsters.contains(&m.id));
        wiki.items.retain(|item, _| known.items.contains(item));
        wiki.equipment
            .retain(|e| known.equipment.iter().any(|id| id.as_str() == e.id));
        wiki.loot
            .retain(|l| known.loot.iter().any(|id| id.as_str() == l.id));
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
    let sold = def.loot.iter().map(|d| WikiDrop {
        kind: DropKind::Loot,
        id: d.id.to_string(),
        chance: d.chance.basis_points(),
        min: d.count.0,
        max: d.count.1,
        rarity: world
            .map
            .loot
            .get(&d.id)
            .map_or_else(Rarity::default, |l| l.rarity),
    });
    // A proof always drops while its mission is under way.
    let quest = def.quest_drop.iter().map(|proof| WikiDrop {
        kind: DropKind::Quest,
        id: proof.to_string(),
        chance: 10_000,
        min: 1,
        max: 1,
        rarity: Rarity::default(),
    });
    let mut loot: Vec<WikiDrop> = items.chain(equipment).chain(sold).chain(quest).collect();
    loot.sort_by_key(|drop| std::cmp::Reverse(drop.chance));
    loot
}

/// A monster's entry.
fn monster_entry(
    world: &World,
    id: &MonsterId,
    def: &world::def::MonsterDef,
    found: &BTreeMap<MonsterId, Vec<InstanceId>>,
) -> WikiMonster {
    let setup = &def.battle;
    let attributes = &setup.stats.attributes;
    let gear = &setup.stats.equipment;
    let places = found.get(id).cloned().unwrap_or_default();
    let rare = world
        .map
        .instances
        .iter()
        .find_map(|(instance_id, instance)| {
            let spawn = instance.rares.iter().find(|rare| &rare.monster == id)?;
            Some(WikiRare {
                instance: instance_id.clone(),
                spots: spawn
                    .nodes
                    .iter()
                    .filter_map(|node| instance.nodes.get(node)?.label.clone())
                    .collect(),
                chance: spawn.chance.basis_points(),
                respawn_hours: spawn.respawn_hours,
            })
        });
    WikiMonster {
        id: id.clone(),
        name: setup.name.clone(),
        tag: def
            .wiki_tag
            .as_ref()
            .map(|tag| format!("ui-wiki-tag-{tag}")),
        level: setup.stats.level,
        max_hp: setup.stats.max_hp,
        max_mp: setup.stats.max_mp,
        attributes: BTreeMap::from([
            ("strength".to_owned(), attributes.strength),
            ("dexterity".to_owned(), attributes.dexterity),
            ("agility".to_owned(), attributes.agility),
            ("vitality".to_owned(), attributes.vitality),
            ("magic".to_owned(), attributes.magic),
            ("spirit".to_owned(), attributes.spirit),
            ("luck".to_owned(), attributes.luck),
        ]),
        equipment: [
            ("weaponAttack", gear.weapon_attack),
            ("weaponMagicAttack", gear.weapon_magic_attack),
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
        status_immunities: setup.all_status_immunities(),
        passives: setup.passives.clone(),
        items: setup.items.clone(),
        script: match &setup.ai {
            Some(Ai::Script(profile)) => Some(profile.clone()),
            _ => None,
        },
        xp: def.xp,
        kalds: KaldsRange {
            low: def.kalds.0,
            high: def.kalds.1,
        },
        loot: loot_of(world, def),
        category: setup.rank,
        rare,
        found_in: places,
        race: setup.race,
        size: setup.size,
    }
}

fn action_entry(world: &World, id: &ActionId, def: &ActionDef) -> WikiAction {
    WikiAction {
        id: id.clone(),
        category: def.category,
        target: def.target,
        mp_cost: def.mp_cost,
        melee: def.melee,
        hits: def.hits,
        effect: serde_json::to_value(&def.effect).unwrap_or_default(),
        also: def
            .also
            .as_deref()
            .and_then(|also| serde_json::to_value(also).ok())
            .unwrap_or_default(),
        numbers: numbers_of_action(def),
        secondary: def.secondary,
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
