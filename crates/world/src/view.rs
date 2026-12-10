//! What the player sees of a [`Game`]: the current instance under its fog
//! of war, the world map, the party, the bags, and the scene on screen.
//! Hidden nodes are never sent; glimpsed ones are sent without their
//! content.

use std::collections::BTreeMap;

use engine::{ActionId, ItemId};
use serde::Serialize;

use crate::def::{NodeKind, QuestGoal, Rank, Sky, Slot, Terrain};
use crate::game::{Game, Loot, Rewards, Scene};
use crate::ids::{
    DialogueId, EquipmentId, HeroId, InstanceId, MonsterId, MusicId, NodeId, Position, QuestId,
    QuestItemId, RegionId, ShopId, ToolId,
};
use crate::save::{Board, GameMode, Posting};
use crate::{ShopGood, World, progression};

/// Everything the game screen shows.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    /// Campaign or Multiplayer.
    pub mode: GameMode,
    /// What is on screen.
    pub scene: SceneView,
    /// The instance the player is in.
    pub instance: InstanceView,
    /// The node the player stands on.
    pub position: NodeId,
    /// The world map's squares: every place above ground, named once
    /// explored.
    pub world_map: Vec<MapSquareView>,
    /// The heroes.
    pub party: Vec<HeroView>,
    /// Money.
    pub kalds: u32,
    /// Items.
    pub inventory: BTreeMap<ItemId, u16>,
    /// Equipment not worn.
    pub bag: Vec<BagEntry>,
    /// What each piece held or worn is and gives.
    pub pieces: BTreeMap<EquipmentId, PieceView>,
    /// Loot carried (name: `loot-<id>`), only worth selling.
    pub loot: BTreeMap<crate::LootId, u16>,
    /// Tools carried (name: `tool-<id>`).
    pub tools: Vec<ToolId>,
    /// Quest items carried (name: `quest-item-<id>`).
    pub quest_items: Vec<QuestItemId>,
    /// Proofs of the hunt carried, by how many (name: `quest-item-<id>`).
    pub proofs: BTreeMap<QuestItemId, u16>,
    /// Sealed boxes carried, by how many (name: `box-<id>`).
    pub boxes: BTreeMap<crate::BoxId, u16>,
    /// The sky over the map.
    pub sky: Sky,
    /// What plays now: the battle's own music, else the place's; silence
    /// when neither has one.
    pub music: Option<MusicId>,
    /// Guild rank, once registered.
    pub rank: Option<Rank>,
    /// The campaign's next step (a Fluent message id).
    pub objective: Option<String>,
    /// Missions under way: the story's, then the board's.
    pub quests: Vec<QuestView>,
}

/// A mission under way (name: `quest-<id>`).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestView {
    /// The mission.
    pub quest: QuestId,
    /// Progress so far.
    pub progress: u16,
    /// Progress that completes it.
    pub count: u16,
}

/// A mission on the Guild's board.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardEntry {
    /// The mission.
    pub quest: QuestId,
    /// Its rank.
    pub rank: Rank,
    /// Proofs it asks for.
    pub count: u16,
    /// Proofs carried (up to `count`).
    pub progress: u16,
    /// The mission under way: the only one whose proofs drop.
    pub active: bool,
    /// Kalds paid when it is handed in.
    pub kalds: u32,
    /// The piece paid besides, from Silver on.
    pub equipment: Option<EquipmentId>,
    /// The proof it asks for (name: `quest-item-<id>`).
    pub item: QuestItemId,
    /// The monsters that drop it.
    pub targets: Vec<QuestTarget>,
    /// Where they are met (name: `instance-<id>`).
    pub places: Vec<InstanceId>,
}

/// A monster a mission is about.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestTarget {
    /// The monster (name: `monster-<id>`).
    pub monster: MonsterId,
    /// Its level.
    pub level: u8,
}

/// The current instance.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceView {
    /// Its id (name: `instance-<id>`).
    pub id: InstanceId,
    /// Its region.
    pub region: RegionId,
    /// Background style.
    pub terrain: Terrain,
    /// Visible nodes.
    pub nodes: Vec<NodeView>,
    /// Trails between visible nodes, at least one end explored.
    pub trails: Vec<TrailView>,
}

/// How much of a node the fog lets through.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fog {
    /// Visited: everything shows.
    Explored,
    /// Next to a visited node: shape only.
    Glimpsed,
    /// Multiplayer: the Campaign never went there; it cannot be entered.
    Barrier,
}

/// A visible node.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    /// Its id.
    pub id: NodeId,
    /// Position in a 1000×1000 box.
    pub x: u16,
    /// Position in a 1000×1000 box.
    pub y: u16,
    /// How much shows.
    pub fog: Fog,
    /// What it is; `None` unless explored.
    pub kind: Option<NodeKindView>,
    /// Fluent message id of its name, when explored and named.
    pub label: Option<String>,
    /// Cannot be entered yet (its way in shows in red).
    pub closed: bool,
}

/// What an explored node is.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum NodeKindView {
    /// A step on the way.
    Path,
    /// Leads to another instance.
    Exit {
        /// Where.
        to: InstanceId,
    },
    /// A fixed fight.
    Battle {
        /// A boss.
        boss: bool,
        /// Already won.
        done: bool,
    },
    /// Loot.
    Chest {
        /// Already opened.
        done: bool,
    },
    /// Someone to talk to.
    Npc {
        /// Fluent message id of the name.
        name: String,
        /// Missions are posted here too ([`crate::GameCommand::Board`]).
        board: bool,
    },
    /// A shop.
    Shop,
    /// A class trainer.
    Trainer,
    /// Heal and return point.
    Temple,
    /// Paid rest.
    Inn {
        /// Kalds per night.
        price: u32,
    },
    /// Does not open yet.
    Sealed,
    /// Something to gather for a mission.
    Gather {
        /// The mission (name: `quest-<id>`).
        quest: QuestId,
        /// The mission is under way: gathering works now.
        active: bool,
    },
}

/// A trail.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrailView {
    /// One end.
    pub a: NodeId,
    /// The other end.
    pub b: NodeId,
    /// Walkable now. A closed one shows in red, and trying it tells why.
    pub open: bool,
    /// Monsters roam it: walking may start a battle, and Ambush at either
    /// end finds them.
    pub wild: bool,
}

/// A square of the world map.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapSquareView {
    /// Where it is, `[column, row]` from the top left.
    pub cell: [u8; 2],
    /// The place, once the player has been there; fog before.
    pub place: Option<MapPlaceView>,
}

/// An explored place on the world map.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlaceView {
    /// The instance (name: `instance-<id>`).
    pub instance: InstanceId,
    /// Its part of the world (name: `region-<id>`).
    pub region: RegionId,
    /// What it looks like.
    pub terrain: Terrain,
    /// The player is in it.
    pub current: bool,
}

/// A hero, as the party menu shows it.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroView {
    /// Which hero (name: `hero-<id>`).
    pub hero: HeroId,
    /// Class id (name: `class-<id>`).
    pub class: String,
    /// Level.
    pub level: u8,
    /// Experience toward the next level.
    pub xp: u32,
    /// Experience the next level needs.
    pub xp_next: u32,
    /// Experience gathered in all, every level included.
    pub xp_total: u32,
    /// HP.
    pub hp: u32,
    /// Max HP.
    pub max_hp: u32,
    /// MP.
    pub mp: u16,
    /// Max MP.
    pub max_mp: u16,
    /// A guest: fights on its own, keeps its own gear and skills.
    pub guest: bool,
    /// Attack, Defense, Magic Attack, Magic Defense, Agility, Luck.
    pub stats: HeroStatsView,
    /// Its seven attributes, gear and passives counted.
    pub attributes: engine::Attributes,
    /// What it wears, by slot.
    pub gear: BTreeMap<Slot, EquipmentId>,
    /// Technics and spells.
    pub actions: Vec<ActionId>,
    /// Its class (its Mastery Tree in the wiki's data).
    pub class_id: crate::ClassId,
    /// Mastery level.
    pub mastery_level: u8,
    /// Mastery experience toward the next level.
    pub mastery_xp: u32,
    /// Mastery experience the next level needs.
    pub mastery_xp_next: u32,
    /// Mastery experience gathered in all, every Mastery level included.
    pub mastery_xp_total: u32,
    /// Mastery points not spent yet.
    pub mastery_points: u32,
    /// Mastery points spent (what a reset gives back).
    pub mastery_points_spent: u32,
    /// Its skills and, for each level reached, the option taken.
    pub skills: BTreeMap<crate::SkillId, Vec<u8>>,
}

/// Derived stats for the party menu.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroStatsView {
    /// The Attack of the hero's blows ([`engine::Stats::attack`]).
    pub attack: u32,
    /// Defense points: Vitality by the class's weight and the Armor
    /// ([`engine::Stats::defense`]).
    pub defense: u16,
    /// The Attack of the hero's spells ([`engine::Stats::magic_attack`]).
    pub magic_attack: u32,
    /// Magic Defense points: Spirit by the class's weight and the
    /// Resistance ([`engine::Stats::magic_defense`]).
    pub magic_defense: u16,
    /// Share of a blow the Defense takes off, in basis points.
    pub defense_cut_bp: u16,
    /// Share of a spell the Magic Defense takes off, in basis points.
    pub magic_defense_cut_bp: u16,
    /// Precision with the weapon in hand ([`engine::Stats::precision`]).
    pub precision: u16,
    /// Evasion ([`engine::Stats::evasion`]).
    pub evasion: u16,
    /// Chance of a perfect dodge, in basis points.
    pub perfect_dodge_bp: u16,
    /// ATB speed, evasion.
    pub agility: u16,
    /// Criticals, status resistance.
    pub luck: u16,
}

/// A piece of equipment as the menu shows it.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceView {
    /// Where it goes.
    pub slot: Slot,
    /// The base level needed to wear it.
    pub level: u8,
    /// How rare it is.
    pub rarity: engine::Rarity,
    /// Its numbers by name (`attack`, `defense`, `magicDefense`, `evasion`,
    /// `criticalChance`, `accuracy`), the non-zero ones.
    pub stats: BTreeMap<String, i32>,
    /// A weapon's damage against small, medium and large foes, in percent
    /// ([`engine::WeaponKind::sizes`]); none for the rest.
    pub vs_size: Option<[u8; 3]>,
    /// A weapon's kind.
    pub weapon: Option<engine::WeaponKind>,
    /// An armor's kind.
    pub armor: Option<crate::def::ArmorKind>,
    /// A shield's kind.
    pub shield: Option<crate::def::ShieldKind>,
    /// What it does in battle (damage against a race, an action set off on
    /// a hit…).
    pub passives: Vec<engine::Passive>,
    /// What it carves from foes of a race.
    pub bounties: Vec<BountyView>,
    /// The set it belongs to, if any.
    pub set: Option<SetView>,
    /// The classes that may wear it (names: `class-<id>`).
    pub classes: Vec<crate::ClassId>,
}

/// An item a piece lets foes of a race leave.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BountyView {
    /// Whose race.
    pub race: engine::Race,
    /// The item (name: `item-<id>`).
    pub item: ItemId,
    /// Its chance, in hundredths of a percent.
    pub chance: u16,
}

impl BountyView {
    /// The bounties of a bonus, as the client sees them.
    #[must_use]
    pub fn of(bonus: &crate::def::GearBonus) -> Vec<Self> {
        bonus
            .bounties
            .iter()
            .map(|bounty| Self {
                race: bounty.race,
                item: bounty.item.clone(),
                chance: bounty.chance.basis_points(),
            })
            .collect()
    }
}

/// A set of pieces and what it gives worn whole.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetView {
    /// Its id (name: `set-<id>`).
    pub id: String,
    /// Its pieces (names: `equipment-<id>`).
    pub pieces: Vec<EquipmentId>,
    /// What the whole set adds, by name (as a piece's bonus).
    pub stats: BTreeMap<String, i32>,
    /// What the whole set does in battle.
    pub passives: Vec<engine::Passive>,
    /// What the whole set carves from foes of a race.
    pub bounties: Vec<BountyView>,
}

impl SetView {
    /// The set `piece` belongs to.
    #[must_use]
    pub fn of_piece(world: &World, piece: &EquipmentId) -> Option<Self> {
        let (id, set) = world
            .map
            .sets
            .iter()
            .find(|(_, set)| set.pieces.contains(piece))?;
        Some(Self {
            id: id.to_string(),
            pieces: set.pieces.clone(),
            stats: set
                .bonus
                .stats()
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
            passives: set.bonus.passives.clone(),
            bounties: BountyView::of(&set.bonus),
        })
    }
}

impl PieceView {
    /// `def` (of id `id`) as the menu shows it.
    #[must_use]
    pub fn of(world: &World, id: &EquipmentId, def: &crate::def::EquipmentDef) -> Self {
        let stats = def.stats();
        Self {
            slot: def.slot,
            level: def.level,
            rarity: def.rarity,
            stats,
            vs_size: def.weapon.map(engine::WeaponKind::sizes),
            weapon: def.weapon,
            armor: def.armor,
            shield: def.shield,
            passives: def.bonus.passives.clone(),
            bounties: BountyView::of(&def.bonus),
            set: SetView::of_piece(world, id),
            classes: world
                .map
                .classes
                .iter()
                .filter(|(_, class)| class.gear.fits(def))
                .map(|(id, _)| id.clone())
                .collect(),
        }
    }
}

/// Unworn equipment.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BagEntry {
    /// Which (name: `equipment-<id>`).
    pub id: EquipmentId,
    /// Where it goes.
    pub slot: Slot,
    /// The base level needed to wear it.
    pub level: u8,
    /// The party members whose class may wear it.
    pub wearers: Vec<HeroId>,
    /// How many.
    pub count: u16,
}

/// The scene on screen.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum SceneView {
    /// Walking the map.
    Map,
    /// A dialogue line.
    Dialogue {
        /// The scene (line text: `dialogue-<id>-<line + 1>`).
        dialogue: DialogueId,
        /// Line index, from 0.
        line: u16,
        /// Fluent message id of the speaker's name; `None` for narration.
        speaker: Option<String>,
        /// Answers to pick after this line (text:
        /// `dialogue-<id>-choice-<n>`); 0 until the last line.
        choices: u8,
    },
    /// A shop window.
    Shop {
        /// The shop.
        shop: ShopId,
        /// Its goods.
        goods: Vec<ShopEntry>,
        /// What the party can sell here and for how much each.
        sales: Vec<ShopEntry>,
    },
    /// A class trainer.
    Trainer {
        /// Party indices of the heroes it can reset (its classes).
        heroes: Vec<u8>,
        /// Kalds a Mastery reset costs here.
        reset_price: u32,
    },
    /// A battle runs (the battle messages carry it).
    Battle,
    /// What a won battle gave.
    Victory {
        /// The rewards.
        rewards: Rewards,
    },
    /// Beaten: back at the Temple, healed.
    Defeat,
    /// Healed at a Temple.
    Rested,
    /// A night at an inn: healed and well rested.
    Slept {
        /// How many seconds of battle the rest lasts.
        seconds: u32,
    },
    /// Opened a chest or a sealed box.
    Found {
        /// What it held.
        loot: Loot,
    },
    /// The Guild's board.
    Board {
        /// Its missions.
        entries: Vec<BoardEntry>,
    },
    /// A board mission handed in.
    Paid {
        /// The mission.
        quest: QuestId,
        /// What it paid.
        loot: Loot,
    },
    /// Beaten in the Campaign: Continue goes back to the last auto save.
    GameOver,
    /// Why a trail stays closed for now.
    Notice {
        /// Fluent message id.
        message: String,
    },
    /// A thought of Tauryen, shown in italics; more may follow at the same
    /// place.
    Thought {
        /// Fluent message id.
        message: String,
        /// Another thought comes after this one.
        more: bool,
    },
}

/// A shop line.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopEntry {
    /// What.
    pub good: ShopGood,
    /// Price in kalds: what it costs, or (a sale) what the shop pays.
    pub price: u32,
    /// How many the player has.
    pub owned: u16,
    /// A piece of equipment's numbers.
    pub piece: Option<PieceView>,
    /// The party members whose class may wear it (equipment only).
    pub wearers: Vec<HeroId>,
}

impl Game {
    /// What the player sees now.
    #[must_use]
    pub fn view(&self) -> GameView {
        let world = &self.world;
        let position = &self.save.position;
        let inventory = self.save.inventory.clone();
        GameView {
            mode: self.mode,
            scene: self.scene_view(),
            instance: self.instance_view(),
            position: position.node.clone(),
            world_map: self.world_map(),
            party: self
                .save
                .party
                .iter()
                .filter_map(|hero| {
                    let class_id = world.map.heroes.get(&hero.hero)?.class.clone();
                    let class = world.map.classes.get(&class_id)?;
                    let stats = world.hero_stats(hero)?;
                    Some(HeroView {
                        hero: hero.hero.clone(),
                        class: class_id.to_string(),
                        level: hero.level,
                        xp: hero.xp,
                        xp_next: progression::xp_to_next(hero.level),
                        xp_total: progression::total_xp(hero.level, hero.xp),
                        hp: hero.hp,
                        max_hp: stats.max_hp,
                        mp: hero.mp,
                        max_mp: stats.max_mp,
                        guest: hero.guest,
                        stats: HeroStatsView {
                            attack: stats
                                .attack(world.actions.get(&class.attack).is_none_or(|a| a.melee)),
                            defense: stats.defense(),
                            magic_attack: stats.magic_attack(),
                            magic_defense: stats.magic_defense(),
                            defense_cut_bp: stats.defense_cut_bp(),
                            magic_defense_cut_bp: stats.magic_defense_cut_bp(),
                            precision: stats.precision(0),
                            evasion: stats.evasion(0),
                            perfect_dodge_bp: stats.perfect_dodge_bp(),
                            agility: stats.attributes.agility,
                            luck: stats.attributes.luck,
                        },
                        attributes: stats.attributes,
                        gear: hero.gear.clone(),
                        actions: world.hero_skills(hero).into_keys().collect(),
                        class_id,
                        mastery_level: hero.mastery.level,
                        mastery_xp: hero.mastery.xp,
                        mastery_xp_next: crate::mastery::mastery_xp_to_next(hero.mastery.level),
                        mastery_xp_total: crate::mastery::total_mastery_xp(
                            hero.mastery.level,
                            hero.mastery.xp,
                        ),
                        mastery_points: world
                            .tree_of(hero)
                            .map_or(0, |tree| hero.mastery.free_points(tree)),
                        mastery_points_spent: world
                            .tree_of(hero)
                            .map_or(0, |tree| hero.mastery.spent(tree)),
                        skills: hero.mastery.skills.clone(),
                    })
                })
                .collect(),
            kalds: self.save.kalds,
            inventory,
            bag: self.bag_entries(),
            pieces: self
                .save
                .bag
                .keys()
                .chain(self.save.party.iter().flat_map(|hero| hero.gear.values()))
                .filter_map(|id| {
                    Some((
                        id.clone(),
                        PieceView::of(world, id, world.map.equipment.get(id)?),
                    ))
                })
                .collect(),
            loot: self.save.loot.clone(),
            tools: self.save.tools.iter().cloned().collect(),
            quest_items: self.save.quest_items.iter().cloned().collect(),
            proofs: self.save.proofs.clone(),
            boxes: self.save.boxes.clone(),
            sky: self.save.sky,
            music: self.music(),
            rank: self.save.rank,
            objective: self.save.objective.clone(),
            quests: self.quests_under_way(),
        }
    }

    /// The battle's own music while one is fought, else the place's.
    fn music(&self) -> Option<MusicId> {
        let battle = self
            .save
            .battle
            .as_ref()
            .filter(|_| self.scene == Scene::Battle)
            .and_then(|battle| battle.music.clone());
        battle.or_else(|| {
            self.world
                .map
                .instances
                .get(&self.save.position.instance)?
                .music
                .clone()
        })
    }

    /// The story's missions under way, then the board's.
    fn quests_under_way(&self) -> Vec<QuestView> {
        let world = &self.world;
        self.save
            .quests
            .iter()
            .filter_map(|(quest, &progress)| {
                let def = world.map.quests.get(quest)?;
                Some(QuestView {
                    quest: quest.clone(),
                    progress,
                    count: def.goal.count(),
                })
            })
            .chain(self.save.board.iter().filter_map(|board| {
                let quest = board.active.as_ref()?;
                let count = world.map.quests.get(quest)?.goal.count();
                Some(QuestView {
                    quest: quest.clone(),
                    progress: self.proofs_toward(quest).min(count),
                    count,
                })
            }))
            .collect()
    }

    /// The party members whose class may wear `def`.
    fn wearers(&self, def: &crate::def::EquipmentDef) -> Vec<HeroId> {
        let world = &self.world;
        self.save
            .party
            .iter()
            .filter(|hero| {
                world
                    .map
                    .heroes
                    .get(&hero.hero)
                    .and_then(|h| world.map.classes.get(&h.class))
                    .is_some_and(|class| class.gear.fits(def))
            })
            .map(|hero| hero.hero.clone())
            .collect()
    }

    /// A line of a shop: for a piece of equipment, its numbers and who may
    /// wear it too.
    fn shop_entry(&self, good: ShopGood, price: u32, owned: u16) -> ShopEntry {
        let piece = match &good {
            ShopGood::Equipment { id } => self.world.map.equipment.get(id).map(|def| (id, def)),
            _ => None,
        };
        let def = piece.map(|(_, def)| def);
        ShopEntry {
            piece: piece.map(|(id, def)| PieceView::of(&self.world, id, def)),
            wearers: def.map_or_else(Vec::new, |def| self.wearers(def)),
            good,
            price,
            owned,
        }
    }

    /// The pieces in the bag, each with the party members who may wear it.
    fn bag_entries(&self) -> Vec<BagEntry> {
        let world = &self.world;
        self.save
            .bag
            .iter()
            .filter_map(|(id, &count)| {
                let def = world.map.equipment.get(id)?;
                Some(BagEntry {
                    id: id.clone(),
                    slot: def.slot,
                    level: def.level,
                    wearers: self.wearers(def),
                    count,
                })
            })
            .collect()
    }

    /// Everything the party carries that a shop buys, with what it pays:
    /// items, pieces in the bag, loot.
    fn sales(&self) -> Vec<ShopEntry> {
        let held = |good: ShopGood, owned: u16| {
            self.world
                .sale_price(&good)
                .map(|price| self.shop_entry(good, price, owned))
        };
        let items = self
            .save
            .inventory
            .iter()
            .filter_map(|(id, &n)| held(ShopGood::Item { id: id.clone() }, n));
        let equipment = self
            .save
            .bag
            .iter()
            .filter_map(|(id, &n)| held(ShopGood::Equipment { id: id.clone() }, n));
        let loot = self
            .save
            .loot
            .iter()
            .filter_map(|(id, &n)| held(ShopGood::Loot { id: id.clone() }, n));
        items.chain(equipment).chain(loot).collect()
    }

    /// The party members a trainer of `classes` trains (no guest).
    fn trained(&self, classes: &[crate::ClassId]) -> Vec<u8> {
        self.save
            .party
            .iter()
            .enumerate()
            .filter(|(_, hero)| {
                !hero.guest
                    && self
                        .world
                        .map
                        .heroes
                        .get(&hero.hero)
                        .is_some_and(|def| classes.contains(&def.class))
            })
            .map(|(index, _)| u8::try_from(index).unwrap_or(u8::MAX))
            .collect()
    }

    fn scene_view(&self) -> SceneView {
        match &self.scene {
            Scene::Map => SceneView::Map,
            Scene::Trainer { classes } => SceneView::Trainer {
                heroes: self.trained(classes),
                reset_price: crate::game::RESET_PRICE,
            },
            Scene::Dialogue { dialogue, line } => {
                let def = self.world.map.dialogues.get(dialogue);
                let lines = def.map_or(0, |def| def.lines.len());
                let last = *line + 1 >= lines;
                SceneView::Dialogue {
                    dialogue: dialogue.clone(),
                    line: u16::try_from(*line).unwrap_or(u16::MAX),
                    speaker: def.and_then(|def| def.lines.get(*line).cloned().flatten()),
                    choices: if last {
                        def.map_or(0, |def| u8::try_from(def.choices.len()).unwrap_or(0))
                    } else {
                        0
                    },
                }
            }
            Scene::Shop { shop } => {
                let def = self.world.map.shops.get(shop);
                let items = def.into_iter().flat_map(|def| &def.items).map(|id| {
                    let owned = self.save.inventory.get(id).copied().unwrap_or(0);
                    (ShopGood::Item { id: id.clone() }, owned)
                });
                let equipment = def.into_iter().flat_map(|def| &def.equipment).map(|id| {
                    let owned = self.save.bag.get(id).copied().unwrap_or(0);
                    (ShopGood::Equipment { id: id.clone() }, owned)
                });
                let tools = def.into_iter().flat_map(|def| &def.tools).map(|id| {
                    let owned = u16::from(self.save.tools.contains(id));
                    (ShopGood::Tool { id: id.clone() }, owned)
                });
                SceneView::Shop {
                    shop: shop.clone(),
                    goods: items
                        .chain(equipment)
                        .chain(tools)
                        .filter_map(|(good, owned)| {
                            let price = self.world.listed_price(&good)?;
                            Some(self.shop_entry(good, price, owned))
                        })
                        .collect(),
                    sales: self.sales(),
                }
            }
            Scene::Battle => SceneView::Battle,
            Scene::Victory { rewards, .. } => SceneView::Victory {
                rewards: rewards.clone(),
            },
            Scene::Defeat => SceneView::Defeat,
            Scene::Rested => SceneView::Rested,
            Scene::Slept => SceneView::Slept {
                seconds: u32::from(engine::WELL_RESTED_TICKS) * engine::TICK_MS / 1000,
            },
            Scene::Notice(message) => SceneView::Notice {
                message: message.clone(),
            },
            Scene::Thought { lines, line } => SceneView::Thought {
                message: lines.get(*line).cloned().unwrap_or_default(),
                more: line + 1 < lines.len(),
            },
            Scene::Found(loot) => SceneView::Found { loot: loot.clone() },
            Scene::GameOver => SceneView::GameOver,
            Scene::Board => SceneView::Board {
                entries: self
                    .save
                    .board
                    .iter()
                    .flat_map(|board| {
                        board
                            .postings
                            .iter()
                            .filter_map(|posting| self.board_entry(board, posting))
                    })
                    .collect(),
            },
            Scene::Paid { quest, loot } => SceneView::Paid {
                quest: quest.clone(),
                loot: loot.clone(),
            },
        }
    }

    /// The proofs carried toward a collecting mission.
    fn proofs_toward(&self, quest: &QuestId) -> u16 {
        match self.world.map.quests.get(quest).map(|def| &def.goal) {
            Some(QuestGoal::Collect { item, .. }) => {
                self.save.proofs.get(item).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// A posting as the board shows it: whom it is about, where, and what
    /// it pays.
    fn board_entry(&self, board: &Board, posting: &Posting) -> Option<BoardEntry> {
        let world = &self.world;
        let def = world.map.quests.get(&posting.quest)?;
        let QuestGoal::Collect { item, count } = &def.goal else {
            return None;
        };
        let targets: Vec<QuestTarget> = world
            .map
            .monsters
            .iter()
            .filter(|(_, m)| m.quest_drop.as_ref() == Some(item))
            .map(|(id, m)| QuestTarget {
                monster: id.clone(),
                level: m.battle.stats.level,
            })
            .collect();
        let found = world.places_of_monsters();
        let mut places: Vec<InstanceId> = Vec::new();
        for t in &targets {
            for place in found.get(&t.monster).map_or(&[][..], |(p, _)| p.as_slice()) {
                if !places.contains(place) {
                    places.push(place.clone());
                }
            }
        }
        Some(BoardEntry {
            quest: posting.quest.clone(),
            rank: def.rank,
            count: *count,
            progress: self.proofs_toward(&posting.quest).min(*count),
            active: board.active.as_ref() == Some(&posting.quest),
            kalds: posting.kalds,
            equipment: posting.equipment.clone(),
            item: item.clone(),
            targets,
            places,
        })
    }

    fn fog_of(&self, position: &Position, neighbors_explored: bool) -> Option<Fog> {
        if self.progress.explored.contains(position) {
            Some(Fog::Explored)
        } else if self.mode == GameMode::Multiplayer {
            neighbors_explored.then_some(Fog::Barrier)
        } else {
            neighbors_explored.then_some(Fog::Glimpsed)
        }
    }

    fn instance_view(&self) -> InstanceView {
        let id = &self.save.position.instance;
        let Some(def) = self.world.map.instances.get(id) else {
            return InstanceView {
                id: id.clone(),
                region: RegionId::new(""),
                terrain: Terrain::Fields,
                nodes: Vec::new(),
                trails: Vec::new(),
            };
        };
        let at = |node: &NodeId| Position {
            instance: id.clone(),
            node: node.clone(),
        };
        let explored = |node: &NodeId| self.progress.explored.contains(&at(node));
        // Every trail counts, closed ones too: a closed way shows (in red)
        // with whatever lies beyond it glimpsed, never hidden.
        let has_explored_neighbor = |node: &NodeId| {
            def.trails
                .iter()
                .any(|t| (&t.a == node && explored(&t.b)) || (&t.b == node && explored(&t.a)))
        };

        let nodes: Vec<NodeView> = def
            .nodes
            .iter()
            .filter_map(|(node_id, node)| {
                let fog = self.fog_of(&at(node_id), has_explored_neighbor(node_id))?;
                let shown = fog == Fog::Explored;
                Some(NodeView {
                    id: node_id.clone(),
                    x: node.x,
                    y: node.y,
                    fog,
                    kind: shown.then(|| self.kind_view(&node.kind)),
                    label: node.label.clone().filter(|_| shown),
                    closed: !self.node_open(&at(node_id)),
                })
            })
            .collect();
        let visible = |node: &NodeId| nodes.iter().any(|n| &n.id == node);
        let trails = def
            .trails
            .iter()
            .filter(|t| visible(&t.a) && visible(&t.b) && (explored(&t.a) || explored(&t.b)))
            .map(|t| TrailView {
                a: t.a.clone(),
                b: t.b.clone(),
                open: self.trail_open(t),
                wild: t.chance > 0 && !t.encounters.is_empty(),
            })
            .collect();
        InstanceView {
            id: id.clone(),
            region: def.region.clone(),
            terrain: def.terrain,
            nodes,
            trails,
        }
    }

    fn kind_view(&self, kind: &NodeKind) -> NodeKindView {
        match kind {
            NodeKind::Path => NodeKindView::Path,
            NodeKind::Exit { to } => NodeKindView::Exit {
                to: to.instance.clone(),
            },
            NodeKind::Battle {
                flag, when, boss, ..
            } => NodeKindView::Battle {
                boss: *boss,
                // Foes not there yet show like beaten ones: nothing to fight.
                done: self.progress.has(flag) || !self.holds(when),
            },
            NodeKind::Chest { flag, .. } => NodeKindView::Chest {
                done: self.progress.has(flag),
            },
            NodeKind::Npc { name, board, .. } => NodeKindView::Npc {
                name: name.clone(),
                board: *board,
            },
            NodeKind::Shop { .. } => NodeKindView::Shop,
            NodeKind::Trainer { .. } => NodeKindView::Trainer,
            NodeKind::Temple => NodeKindView::Temple,
            NodeKind::Inn { price } => NodeKindView::Inn { price: *price },
            NodeKind::Sealed => NodeKindView::Sealed,
            NodeKind::Gather { quest, .. } => NodeKindView::Gather {
                quest: quest.clone(),
                active: self.save.quests.contains_key(quest),
            },
        }
    }

    /// Every instance above ground as a square, named where the player
    /// has been.
    fn world_map(&self) -> Vec<MapSquareView> {
        let here = &self.save.position.instance;
        self.world
            .map
            .instances
            .iter()
            .filter_map(|(id, def)| {
                let explored = self
                    .progress
                    .explored
                    .iter()
                    .any(|position| &position.instance == id);
                Some(MapSquareView {
                    cell: def.cell?,
                    place: explored.then(|| MapPlaceView {
                        instance: id.clone(),
                        region: def.region.clone(),
                        terrain: def.terrain,
                        current: id == here,
                    }),
                })
            })
            .collect()
    }
}
