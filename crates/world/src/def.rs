//! The world as content describes it (`content/world/`): regions,
//! instances, nodes and trails, heroes and their classes, monsters,
//! dialogues, shops and equipment. Read-only at runtime.
//!
//! Display names are Fluent messages derived from ids (`region-<id>`,
//! `instance-<id>`, `hero-<id>`, `class-<id>`, `monster-<id>`,
//! `equipment-<id>`); dialogue lines are `dialogue-<id>-<n>` (from 1) and
//! choices `dialogue-<id>-choice-<n>`.

use std::collections::{BTreeMap, BTreeSet};

use engine::{ActionId, CombatantSetup, Gambit, ItemId};
use serde::{Deserialize, Serialize};

use crate::ids::{
    BoxId, ClassId, DialogueId, EquipmentId, Flag, HeroId, InstanceId, LootId, MonsterId, MusicId,
    NodeId, Position, QuestId, QuestItemId, RegionId, SetId, ShopId, ToolId,
};

/// Everything in `content/world/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldDef {
    /// Where a new game starts.
    pub start: StartDef,
    /// The parts of the world (`region-<id>` names each) that group
    /// instances; the world map writes them under the places' names.
    pub regions: BTreeSet<RegionId>,
    /// Close-up maps.
    pub instances: BTreeMap<InstanceId, InstanceDef>,
    /// Hero classes.
    pub classes: BTreeMap<ClassId, ClassDef>,
    /// Each class's Mastery Tree (`content/world/trees.json`).
    pub trees: BTreeMap<ClassId, crate::mastery::TreeDef>,
    /// Story heroes.
    pub heroes: BTreeMap<HeroId, HeroDef>,
    /// Monster kinds.
    pub monsters: BTreeMap<MonsterId, MonsterDef>,
    /// Dialogue scenes.
    pub dialogues: BTreeMap<DialogueId, DialogueDef>,
    /// Shop stocks.
    pub shops: BTreeMap<ShopId, ShopDef>,
    /// Weapons, armor, shields, capes and accessories.
    pub equipment: BTreeMap<EquipmentId, EquipmentDef>,
    /// Sets of pieces, by id: worn together, they give their bonus.
    pub sets: BTreeMap<SetId, SetDef>,
    /// What monsters leave that is only worth selling
    /// (`content/world/loot.json`).
    pub loot: BTreeMap<LootId, LootDef>,
    /// Missions (`content/world/quests.json`).
    pub quests: BTreeMap<QuestId, QuestDef>,
    /// What a mission of each rank pays (`content/world/rewards.json`).
    pub rewards: BTreeMap<Rank, RankReward>,
    /// Sealed boxes (`content/world/boxes.json`).
    pub boxes: BTreeMap<BoxId, BoxDef>,
    /// Tools that open secret trails (`content/world/tools.json`).
    pub tools: BTreeMap<ToolId, ToolDef>,
    /// Items the story asks the party to carry
    /// (`content/world/quest-items.json`).
    pub quest_items: BTreeSet<QuestItemId>,
}

/// A Guild rank: of an adventurer, a mission, a monster or an area
/// (`STORY.md`, Guilda de Aventureiros).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    /// Levels 1–15.
    Bronze,
    /// Levels 16–30.
    Silver,
    /// Levels 31–45.
    Gold,
    /// Levels 46–60.
    Platinum,
    /// Levels 61–80.
    Diamond,
    /// Levels 81–99.
    Orichalcum,
    /// Level 100 and above: whoever has slain a legendary monster.
    Dracite,
}

impl Rank {
    /// The rank of a monster or an area of `level`.
    ///
    /// # Examples
    ///
    /// ```
    /// use world::def::Rank;
    ///
    /// assert_eq!(Rank::of_level(15), Rank::Bronze);
    /// assert_eq!(Rank::of_level(33), Rank::Gold);
    /// assert_eq!(Rank::of_level(120), Rank::Dracite);
    /// ```
    #[must_use]
    pub fn of_level(level: u8) -> Self {
        match level {
            0..=15 => Self::Bronze,
            16..=30 => Self::Silver,
            31..=45 => Self::Gold,
            46..=60 => Self::Platinum,
            61..=80 => Self::Diamond,
            81..=99 => Self::Orichalcum,
            _ => Self::Dracite,
        }
    }
}

/// A mission (name: `quest-<id>`, e.g. "Rats in the bakery"). It pays
/// what its rank pays ([`RankReward`]), drawn anew each time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestDef {
    /// Its rank: what it pays, and on a board, who sees it.
    pub rank: Rank,
    /// What completes it.
    pub goal: QuestGoal,
    /// Posted on the Guild's board (always a collecting mission, handed
    /// in there); otherwise the story starts it and it completes itself.
    #[serde(default)]
    pub board: bool,
    /// Boxes paid besides the rank's reward.
    #[serde(default)]
    pub boxes: Vec<BoxId>,
    /// Scenes on the way, played once the progress reaches `at`.
    #[serde(default)]
    pub events: Vec<QuestEvent>,
}

/// What a mission of a rank pays: kalds drawn between the two, and from
/// Silver on, a piece drawn from the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RankReward {
    /// The kalds.
    pub kalds: KaldsRange,
    /// The pieces, one drawn evenly; none for no piece.
    #[serde(default)]
    pub equipment: Vec<EquipmentId>,
}

/// A sealed box (name: `box-<id>`): opened from the menu, it gives one
/// piece drawn evenly from its list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoxDef {
    /// What may come out.
    pub pieces: Vec<EquipmentId>,
}

/// What completes a mission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum QuestGoal {
    /// Defeat `count` monsters of these kinds.
    Kill {
        /// The kinds that count.
        monsters: Vec<MonsterId>,
        /// How many.
        count: u16,
    },
    /// Gather `count` of something at the places that yield it
    /// ([`NodeKind::Gather`]).
    Gather {
        /// How many.
        count: u16,
    },
    /// Bring `count` of a quest item that monsters drop, one each, only
    /// while the mission is under way ([`MonsterDef::quest_drop`]).
    Collect {
        /// The item.
        item: QuestItemId,
        /// How many.
        count: u16,
    },
}

impl QuestGoal {
    /// Progress needed to complete it.
    #[must_use]
    pub fn count(&self) -> u16 {
        match self {
            Self::Kill { count, .. } | Self::Gather { count } | Self::Collect { count, .. } => {
                *count
            }
        }
    }
}

/// A scene a mission plays on the way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestEvent {
    /// Progress that triggers it.
    pub at: u16,
    /// The scene.
    pub dialogue: DialogueId,
}

/// A new game (`content/world/start.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartDef {
    /// Content version. Raised when a change leaves old saves pointing at
    /// places or story that no longer exist: saves of another version start
    /// over.
    #[serde(default)]
    pub epoch: u32,
    /// Where the player appears; also the first return point after a defeat.
    pub position: Position,
    /// The heroes in the party, in order.
    pub party: Vec<HeroId>,
    /// Starting money.
    pub kalds: u32,
    /// Starting items.
    #[serde(default)]
    pub inventory: BTreeMap<ItemId, u16>,
}

/// The look of an instance's background.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Terrain {
    /// Open fields, farms, a village.
    Fields,
    /// Dense forest.
    Forest,
    /// Inside a city.
    Town,
    /// Underground tunnels and tombs.
    Crypt,
}

/// The sky over the map: weather and time of day, set by the story.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sky {
    /// Daylight, no rain.
    #[default]
    Clear,
    /// Rain.
    Rain,
    /// Night and rain.
    NightRain,
}

impl Sky {
    /// Plain daylight.
    #[must_use]
    pub fn is_clear(&self) -> bool {
        *self == Self::Clear
    }
}

/// A close-up map: nodes joined by trails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstanceDef {
    /// The part of the world it belongs to.
    pub region: RegionId,
    /// Background style.
    pub terrain: Terrain,
    /// Its square on the world map, `[column, row]` from the top left; none
    /// underground (as for a dungeon).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell: Option<[u8; 2]>,
    /// A town's main point (Valcrest's Guild): where a save left in a place
    /// that no longer exists comes back to, for the last town visited.
    #[serde(default)]
    pub hub: Option<NodeId>,
    /// What plays while the party walks here (silence when absent).
    #[serde(default)]
    pub music: Option<MusicId>,
    /// Its points.
    pub nodes: BTreeMap<NodeId, NodeDef>,
    /// Paths between two nodes, usable both ways.
    pub trails: Vec<TrailDef>,
    /// The place's Elite, drawn now and then into its fights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elite: Option<EliteDef>,
    /// Its Minibosses (and Bosses met at a fixed spot), back hours after
    /// they fall.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rares: Vec<RareSpawn>,
}

/// A place's Elite (`PLAN.md`, Categorias de monstro): in about one fight
/// in twenty of its trails, it takes the place of one of the group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EliteDef {
    /// The monster.
    pub monster: MonsterId,
    /// When the Campaign starts meeting it (the Online mode always does).
    #[serde(default)]
    pub when: Condition,
}

/// A foe met at a few spots of a place, by chance, while it is up: once it
/// falls, it is gone for everyone until it comes back, `respawn_hours`
/// later (`PLAN.md`, Categorias de monstro).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RareSpawn {
    /// The monster (a Miniboss or a Boss).
    pub monster: MonsterId,
    /// Where it may be met: arriving there draws it.
    pub nodes: Vec<NodeId>,
    /// The chance on each arrival.
    pub chance: Chance,
    /// It comes back between the first and the second, in hours of real
    /// time.
    pub respawn_hours: [u8; 2],
}

/// Flags a node, trail, event or talk needs (`requires`) or must not have
/// (`forbids`), tools the party must carry (`tools`) and heroes who must be
/// in it (`party`), to be available; written as its `when` field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Condition {
    /// All of these must be set.
    pub requires: Vec<Flag>,
    /// None of these may be set.
    pub forbids: Vec<Flag>,
    /// The party must carry all of these (a secret trail).
    pub tools: Vec<ToolId>,
    /// These heroes must be in the party (a conversation between them).
    pub party: Vec<HeroId>,
}

/// A point of an instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NodeDef {
    /// Position in a 1000×1000 box.
    pub x: u16,
    /// Position in a 1000×1000 box.
    pub y: u16,
    /// Fluent message id of its name, when it has one ("Temple").
    #[serde(default)]
    pub label: Option<String>,
    /// What it is.
    pub kind: NodeKind,
    /// When it can be entered (a closed one shows on the map, its way in
    /// drawn red).
    #[serde(default)]
    pub when: Condition,
    /// Story scenes played on arrival: the first whose condition holds (the
    /// night before the gate's other reasons).
    #[serde(default)]
    pub events: Vec<EventDef>,
    /// What Tauryen thinks here when Enter finds nothing else to do: the
    /// first set whose condition holds. Its description is always
    /// `place-<instance>-<node>`.
    #[serde(default)]
    pub thoughts: Vec<ThoughtsDef>,
    /// Conversations of the party here, when Enter finds nothing else to do:
    /// the first one not seen yet whose condition holds plays, once per save,
    /// before any thought. Never announced; never part of the plot.
    #[serde(default)]
    pub banter: Vec<TalkDef>,
}

/// Thoughts of Tauryen at a node, read one per Enter; the last repeats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThoughtsDef {
    /// Names the set: its lines are `thought-<instance>-<node>-<key>-<n>`,
    /// `n` from 1 to `count`.
    pub key: String,
    /// How many lines.
    pub count: u8,
    /// When this set is the one (after the Lich, with Lyra along…).
    #[serde(default)]
    pub when: Condition,
}

/// A scene a node plays when the player arrives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventDef {
    /// The scene.
    pub dialogue: DialogueId,
    /// When it plays; its own effects normally set a flag it forbids, so it
    /// plays once.
    #[serde(default)]
    pub when: Condition,
}

/// What a node does when the player interacts with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NodeKind {
    /// Nothing; a step on the way.
    Path,
    /// Leads to a node of another instance (a road out, stairs).
    Exit {
        /// Where it leads.
        to: Position,
    },
    /// A fixed fight, won once.
    Battle {
        /// The enemies, in order.
        monsters: Vec<MonsterId>,
        /// Set when won; the fight is gone afterwards.
        flag: Flag,
        /// When the foes are there at all (the Silver Harpy only during its
        /// hunt); the place itself stays open.
        #[serde(default)]
        when: Condition,
        /// A boss: no ambush.
        #[serde(default)]
        boss: bool,
        /// Its own music; the place's keeps playing when absent.
        #[serde(default)]
        music: Option<MusicId>,
        /// Story effects of winning.
        #[serde(default)]
        on_win: Vec<StoryEffect>,
    },
    /// Loot, taken once.
    Chest {
        /// Set when opened.
        flag: Flag,
        /// Items inside.
        #[serde(default)]
        items: BTreeMap<ItemId, u16>,
        /// Weapons or armor inside.
        #[serde(default)]
        equipment: Vec<EquipmentId>,
        /// Money inside.
        #[serde(default)]
        kalds: u32,
    },
    /// Someone to talk to; the first talk whose condition holds plays.
    Npc {
        /// Fluent message id of the name, shown on the map.
        name: String,
        /// The talks, in priority order.
        talks: Vec<TalkDef>,
        /// The Guild's board is here: missions of the player's rank
        /// ([`QuestDef::board`]).
        #[serde(default)]
        board: bool,
    },
    /// Buy and sell.
    Shop {
        /// The stock.
        shop: ShopId,
    },
    /// Heals the party for free and becomes the return point after a defeat.
    Temple,
    /// A class trainer: resets the Mastery Tree of a hero of its classes,
    /// for kalds.
    Trainer {
        /// The classes it trains.
        classes: Vec<ClassId>,
    },
    /// Heals the party and leaves it well rested
    /// ([`engine::StatusKind::WellRested`]), for a price.
    Inn {
        /// Kalds per night, for each member of the party.
        price: u32,
    },
    /// A place that does not open yet (a locked door, a shop for later);
    /// its label says what it is (or "???").
    Sealed,
    /// Something to gather for a mission under way (herbs on a river
    /// bank): each try yields `min..=max` of it and draws a fight from
    /// `encounters` (never an ambush); the yield counts once it is won.
    Gather {
        /// The mission it counts for ([`QuestGoal::Gather`]).
        quest: QuestId,
        /// Fewest per try.
        min: u16,
        /// Most per try.
        max: u16,
        /// The fights a try draws, by weight.
        encounters: Vec<EncounterGroup>,
    },
}

/// One possible talk of an NPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TalkDef {
    /// The scene.
    pub dialogue: DialogueId,
    /// When this talk is the one.
    #[serde(default)]
    pub when: Condition,
}

/// A path between two nodes of the same instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrailDef {
    /// One end.
    pub a: NodeId,
    /// The other end.
    pub b: NodeId,
    /// Chance of a battle when walking it, in percent.
    #[serde(default)]
    pub chance: u8,
    /// The fixed groups met on it, by weight. Only groups of up to 3
    /// monsters (up to the party's size when it is larger) can be drawn.
    #[serde(default)]
    pub encounters: Vec<EncounterGroup>,
    /// When it is open.
    #[serde(default)]
    pub when: Condition,
    /// Shown (a Fluent message id) when the party, carrying its tools, tries
    /// it while the story keeps it closed: a reminder of what comes first,
    /// rather than a plain refusal.
    #[serde(default)]
    pub closed_notice: Option<String>,
    /// Like `closed_notice`, as a scene: someone tells the party why not yet
    /// (Lyra and her report, the guards at the sewer).
    #[serde(default)]
    pub closed_scene: Option<DialogueId>,
}

/// Monsters met together on a trail: a combination chosen by hand, so a
/// strong monster never comes in numbers the area's level cannot take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EncounterGroup {
    /// Relative chance among the trail's groups.
    pub weight: u16,
    /// The enemies, in order.
    pub monsters: Vec<MonsterId>,
    /// When it can be met (a group too big before an ally joins).
    #[serde(default)]
    pub when: Condition,
}

/// Something the story does: after a dialogue, a choice or a won fight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum StoryEffect {
    /// Sets a story flag.
    SetFlag {
        /// The flag.
        flag: Flag,
    },
    /// A hero joins the party. One who left before comes back as they were;
    /// otherwise at `level`, or at the party's average level.
    Join {
        /// The hero.
        hero: HeroId,
        /// Level of a hero who never joined before.
        #[serde(default)]
        level: Option<u8>,
        /// A guest: fights on its own; the player does not command it.
        #[serde(default)]
        guest: bool,
        /// A guest's skills for this stay, each at level 1 (none given: the
        /// hero's own [`HeroDef::guest_skills`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        skills: Option<Vec<ActionId>>,
    },
    /// A hero leaves the party, keeping their level and gear for a return.
    Leave {
        /// The hero.
        hero: HeroId,
    },
    /// Shows the campaign's next step at the top of the screen (a Fluent
    /// message id), or hides it.
    Objective {
        /// The message; `None` clears it.
        #[serde(default)]
        message: Option<String>,
    },
    /// Sets the player's Guild rank.
    SetRank {
        /// The new rank.
        rank: Rank,
    },
    /// Gives the player a mission, without the board.
    StartQuest {
        /// The mission.
        quest: QuestId,
        /// Progress it starts with (a hunt others had begun).
        #[serde(default)]
        progress: u16,
    },
    /// The sky over the map from now on (rain, night).
    Sky {
        /// The weather and time of day.
        sky: Sky,
    },
    /// Items into the bag.
    Give {
        /// The item.
        item: ItemId,
        /// How many.
        count: u16,
    },
    /// A weapon or armor into the bag.
    GiveEquipment {
        /// Which.
        id: EquipmentId,
    },
    /// Money.
    Kalds {
        /// How much.
        amount: u32,
    },
    /// Heals the whole party.
    Heal,
    /// Starts a fight; `on_win` runs after a victory.
    Battle {
        /// The enemies, in order.
        monsters: Vec<MonsterId>,
        /// A boss: the Campaign saves right before it starts.
        #[serde(default)]
        boss: bool,
        /// Its own music; the place's keeps playing when absent.
        #[serde(default)]
        music: Option<MusicId>,
        /// Effects of winning.
        #[serde(default)]
        on_win: Vec<StoryEffect>,
        /// Effects of running away when a foe offers an escape
        /// ([`engine::CombatantSetup::escape_offer`]): no rewards, then these.
        #[serde(default)]
        on_escape: Vec<StoryEffect>,
    },
    /// The Campaign saves here: a defeat comes back to this moment.
    Autosave,
    /// A scene takes a quest item from the party (handed over).
    TakeQuestItem {
        /// The item.
        item: QuestItemId,
    },
    /// Moves the party to another place without walking (a cut to the next
    /// scene of the story).
    Travel {
        /// Where.
        to: Position,
    },
    /// Plays a scene once the screen is free (after a battle's rewards).
    Scene {
        /// The scene.
        dialogue: DialogueId,
    },
}

/// The seven attributes, by name: what a class reaches at level 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Targets {
    /// Strength.
    pub strength: u16,
    /// Dexterity.
    pub dexterity: u16,
    /// Agility.
    pub agility: u16,
    /// Vitality.
    pub vitality: u16,
    /// Magic.
    pub magic: u16,
    /// Spirit.
    pub spirit: u16,
    /// Luck.
    pub luck: u16,
}

impl Targets {
    /// The seven values, in attribute order.
    #[must_use]
    pub fn values(self) -> [u16; 7] {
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

    /// From the seven values, in attribute order.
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

/// One step of a Mastery build: a skill raised one level, and the choice
/// taken at that level (index among the level's options).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Raise {
    /// The skill.
    pub skill: crate::ids::SkillId,
    /// Which option of the level, 0 for the first.
    #[serde(default)]
    pub pick: u8,
}

/// Where a story hero's Mastery starts when it joins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MasteryStart {
    /// Mastery level.
    #[serde(default)]
    pub level: u8,
    /// Skills it already knows, raised in this order, free.
    #[serde(default)]
    pub skills: Vec<Raise>,
}

/// A hero class: how it grows (`PLAN.md` §3, Atributos) and how it fights.
/// What it learns is its Mastery Tree (`content/world/trees.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClassDef {
    /// How its max HP grows: with the level and with Vitality.
    pub hp: Pool,
    /// How its max MP grows: with the level and with Spirit.
    pub mp: Pool,
    /// What the class gives on its own at level 99 (about 100, 100, 75, 75,
    /// 60, 50, 40): every level adds its share, no points spent.
    pub curve: Targets,
    /// What a story hero of the class reaches at level 99 once its points
    /// are placed (two at 255, a third about halfway, the rest a little):
    /// the story's distribution, and the "grow like the story" option.
    pub story: Targets,
    /// Fights from afar: foes pick it less while a close-range ally stands.
    #[serde(default)]
    pub ranged: bool,
    /// The class's basic attack.
    pub attack: ActionId,
    /// The order the engine spends a story hero's Mastery points in (the
    /// campaign bot; a guest).
    #[serde(default)]
    pub build: Vec<Raise>,
    /// The gambits a hero of the class starts with: how it fights when the
    /// engine plays it (auto-battle, guests, simulator). A hero follows the
    /// ones whose actions it knows.
    pub gambits: Vec<Gambit>,
    /// What it may wear: its armor kind (none: no armor pieces), shield
    /// kinds and weapon kinds.
    #[serde(default)]
    pub gear: ClassGear,
    /// What a point of Vitality and of Spirit are worth to the class in
    /// Defense and Magic Defense points (`PLAN.md`, Defesa).
    pub defense: ClassDefense,
}

/// What a point of Vitality and of Spirit are worth in Defense and Magic
/// Defense points (`1.5` a point).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClassDefense {
    /// A point of Vitality.
    pub vitality: Hundredths,
    /// A point of Spirit.
    pub spirit: Hundredths,
}

impl ClassDefense {
    /// As the engine reads it.
    #[must_use]
    pub fn weights(self) -> engine::DefenseWeights {
        let hundredths = |n: Hundredths| u16::try_from(n.hundredths()).unwrap_or(u16::MAX);
        engine::DefenseWeights {
            vitality: hundredths(self.vitality),
            spirit: hundredths(self.spirit),
        }
    }
}

/// How a class's max HP or MP grows (`PLAN.md`, HP e MP):
/// `base + level × levelⁿ + attribute × weight × multiplier`, with Vitality
/// for HP and Spirit for MP (see `progression::max_of`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pool {
    /// What it has at level 0 with no Vitality (or Spirit).
    pub base: Hundredths,
    /// How much each step of the level curve adds.
    pub level: Hundredths,
    /// How much each point of Vitality (or Spirit) is worth to the class,
    /// on top of the pool's own weight.
    pub multiplier: Hundredths,
}

/// A number with up to two decimals, written as one in the content
/// (`10.25`) and kept as hundredths (1025), so classes compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Hundredths(u32);

impl Hundredths {
    /// The number as a float, for formulas with a fractional power.
    #[must_use]
    pub fn value(self) -> f64 {
        f64::from(self.0) / 100.0
    }

    /// The number in hundredths (`1.5` is 150).
    #[must_use]
    pub fn hundredths(self) -> u32 {
        self.0
    }
}

impl TryFrom<f64> for Hundredths {
    type Error = String;

    /// Reads a number from 0 up, with at most two decimals.
    fn try_from(number: f64) -> Result<Self, Self::Error> {
        let hundredths = utils::numbers::round_to_u32(number * 100.0);
        if number < 0.0 || (f64::from(hundredths) - number * 100.0).abs() > 1e-6 {
            return Err(format!(
                "expected a number from 0 with at most two decimals, got {number}"
            ));
        }
        Ok(Self(hundredths))
    }
}

impl From<Hundredths> for f64 {
    fn from(number: Hundredths) -> Self {
        number.value()
    }
}

/// The equipment a class may wear (`PLAN.md`, Equipamento).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClassGear {
    /// Its armor kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armor: Option<ArmorKind>,
    /// Its shield kinds.
    #[serde(default)]
    pub shields: Vec<ShieldKind>,
    /// Its weapon kinds.
    #[serde(default)]
    pub weapons: Vec<engine::WeaponKind>,
}

impl ClassGear {
    /// Whether a class with this gear may wear `piece`.
    #[must_use]
    pub fn fits(&self, piece: &EquipmentDef) -> bool {
        match piece.slot {
            Slot::RightHand => piece.weapon.is_some_and(|w| self.weapons.contains(&w)),
            Slot::LeftHand => piece.shield.is_some_and(|s| self.shields.contains(&s)),
            Slot::Head | Slot::Chest | Slot::Legs | Slot::Feet => {
                piece.armor.is_some() && piece.armor == self.armor
            }
            Slot::Cape | Slot::Accessory => true,
        }
    }
}

/// A story hero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HeroDef {
    /// The class.
    pub class: ClassId,
    /// What it wears on joining, by slot.
    #[serde(default)]
    pub gear: BTreeMap<Slot, EquipmentId>,
    /// What it carries as a guest, renewed for every battle: a guest never
    /// draws on the player's bag.
    #[serde(default)]
    pub guest_items: BTreeMap<ItemId, u16>,
    /// Its Mastery when it joins: level and the skills it already knows.
    #[serde(default)]
    pub mastery: MasteryStart,
    /// The skills it fights with as a guest, each at level 1, unless the
    /// scene that brings it names others; on top of its Mastery.
    #[serde(default)]
    pub guest_skills: Vec<ActionId>,
    /// How it fights when nobody commands it (a guest), instead of its
    /// class's gambits; empty: the class's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gambits: Vec<Gambit>,
}

/// A monster kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MonsterDef {
    /// How it fights (its `name` must be `monster-<id>`).
    pub battle: CombatantSetup,
    /// Experience for each standing hero.
    pub xp: u32,
    /// Money it drops, drawn between the two.
    pub kalds: KaldsRange,
    /// Items it may drop.
    #[serde(default)]
    pub drops: Vec<Drop>,
    /// Weapons and armor it may drop.
    #[serde(default)]
    pub equipment_drops: Vec<EquipmentDrop>,
    /// Quest items it always leaves when it falls (Grosk's Healing Pills).
    #[serde(default)]
    pub quest_items: Vec<QuestItemId>,
    /// What it leaves that is only worth selling.
    #[serde(default)]
    pub loot: Vec<LootDrop>,
    /// What a collecting mission asks of it, the proof it was slain: one
    /// drops from each, only while such a mission is under way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest_drop: Option<QuestItemId>,
    /// A note beside its name in the wiki only (`ui-wiki-tag-<tag>`), to
    /// tell it from another of the same name; battles show the name alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki_tag: Option<String>,
}

/// An item a piece lets a foe of `race` leave, besides its own drops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bounty {
    /// Whose race.
    pub race: engine::Race,
    /// The item.
    pub item: ItemId,
    /// Its chance, for each such foe beaten.
    pub chance: Chance,
}

/// Loot a monster may leave (rolled like a [`Drop`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LootDrop {
    /// The loot.
    pub id: LootId,
    /// Its chance.
    pub chance: Chance,
    /// How many come when it drops (1 by default).
    #[serde(default)]
    pub count: DropCount,
}

/// Something only worth selling: a fang, a pelt, a slime's core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LootDef {
    /// Kalds a shop pays for one.
    pub price: u32,
    /// How rare it is (its color).
    #[serde(default)]
    pub rarity: engine::Rarity,
}

/// An item a monster may drop. Every drop of a monster rolls on its own: all
/// of them may come at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Drop {
    /// The item.
    pub item: ItemId,
    /// Its chance.
    pub chance: Chance,
    /// How many come when it drops, drawn between the two (1 by default).
    #[serde(default)]
    pub count: DropCount,
}

/// A weapon, armor or accessory a monster may drop (rolled like a [`Drop`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EquipmentDrop {
    /// The piece.
    pub id: EquipmentId,
    /// Its chance.
    pub chance: Chance,
    /// How many come when it drops (1 by default).
    #[serde(default)]
    pub count: DropCount,
}

/// How many of a drop come: `[min, max]`, drawn evenly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DropCount(pub u16, pub u16);

/// Money a monster drops: `[low, high]`, drawn evenly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KaldsRange(pub u32, pub u32);

impl Default for DropCount {
    fn default() -> Self {
        Self(1, 1)
    }
}

/// A drop chance in hundredths of a percent (1 = 0.01%, 10 000 = 100%),
/// written as text in the content: `"25%"`, `"0.05%"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Chance(u16);

impl Chance {
    /// The chance of a Unique item: 0.01%.
    pub const UNIQUE: Self = Self(1);

    /// In hundredths of a percent.
    #[must_use]
    pub fn basis_points(self) -> u16 {
        self.0
    }
}

impl TryFrom<String> for Chance {
    type Error = String;

    /// Reads `"25%"` or `"0.05%"`: up to two decimals, from 0.01% to 100%.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        let invalid = || format!("a chance is written like \"25%\" or \"0.05%\", not {text:?}");
        let number = text.strip_suffix('%').ok_or_else(invalid)?;
        let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
        if fraction.len() > 2 {
            return Err(invalid());
        }
        let whole: u32 = whole.parse().map_err(|_| invalid())?;
        let fraction: u32 = if fraction.is_empty() {
            0
        } else {
            format!("{fraction:0<2}").parse().map_err(|_| invalid())?
        };
        let points = whole * 100 + fraction;
        if (1..=10_000).contains(&points) {
            u16::try_from(points).map(Self).map_err(|_| invalid())
        } else {
            Err(format!("a chance goes from 0.01% to 100%, not {text}"))
        }
    }
}

impl From<Chance> for String {
    fn from(chance: Chance) -> Self {
        let (whole, fraction) = (chance.0 / 100, chance.0 % 100);
        match fraction {
            0 => format!("{whole}%"),
            f if f % 10 == 0 => format!("{whole}.{}%", f / 10),
            f => format!("{whole}.{f:02}%"),
        }
    }
}

/// A dialogue scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DialogueDef {
    /// Who says each line, in order: a Fluent message id of the speaker's
    /// name (`hero-lyra`, `npc-brenna`), or `null` for narration. Line `n`'s
    /// text is `dialogue-<id>-<n>`.
    pub lines: Vec<Option<String>>,
    /// Answers offered after the last line; empty for none.
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
    /// Effects when the scene ends (after the choice's own).
    #[serde(default)]
    pub effects: Vec<StoryEffect>,
}

/// An answer in a dialogue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChoiceDef {
    /// Effects of choosing it.
    #[serde(default)]
    pub effects: Vec<StoryEffect>,
}

/// What a shop sells. Every shop asks the listed price
/// ([`crate::World::listed_price`]), so a good costs the same wherever it
/// is sold; any shop buys back for a fifth ([`crate::World::sale_price`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShopDef {
    /// Items.
    #[serde(default)]
    pub items: Vec<ItemId>,
    /// Weapons and armor.
    #[serde(default)]
    pub equipment: Vec<EquipmentId>,
    /// Tools (sold once: the party never needs two).
    #[serde(default)]
    pub tools: Vec<ToolId>,
}

/// A tool that opens secret trails (name: `tool-<id>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolDef {
    /// Its price in kalds; shops never buy it back.
    pub price: u32,
}

/// Where a piece of equipment goes.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    /// The weapon.
    RightHand,
    /// A shield; empty under a two-handed weapon.
    LeftHand,
    /// Armor: a helm, a hood, a hat.
    Head,
    /// Armor: the body.
    Chest,
    /// Armor: the legs.
    Legs,
    /// Armor: boots, shoes.
    Feet,
    /// A cape (rare: never sold).
    Cape,
    /// A ring, an amulet (rare: never sold).
    Accessory,
}

impl Slot {
    /// Every slot, in the order a hero's gear is listed.
    pub const ALL: [Self; 8] = [
        Self::RightHand,
        Self::LeftHand,
        Self::Head,
        Self::Chest,
        Self::Legs,
        Self::Feet,
        Self::Cape,
        Self::Accessory,
    ];

    /// Whether it takes a piece of armor (of the class's armor kind).
    #[must_use]
    pub fn is_armor(self) -> bool {
        matches!(self, Self::Head | Self::Chest | Self::Legs | Self::Feet)
    }
}

/// What armor is made of; each class wears one kind.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorKind {
    /// Plates and mail: the most Defense, little Magic Defense.
    Metal,
    /// Hides: some of both, and evasion.
    Leather,
    /// Cloth and robes: little Defense, the most Magic Defense.
    Fabric,
}

/// What a shield is; a class may carry one, two or all three kinds.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShieldKind {
    /// A tower of metal: the most Defense.
    Heavy,
    /// A sturdy round shield: Defense and Magic Defense.
    Sturdy,
    /// A buckler: little Defense, some evasion.
    Light,
}

/// What a piece (or a whole set) gives on top of its own numbers
/// (`PLAN.md`, Efeitos de equipamento). An attribute may be negative: the
/// price of a piece that gives much.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct GearBonus {
    /// Strength.
    pub strength: i16,
    /// Dexterity.
    pub dexterity: i16,
    /// Agility (a dagger's lightness).
    pub agility: i16,
    /// Vitality.
    pub vitality: i16,
    /// Magic.
    pub magic: i16,
    /// Spirit.
    pub spirit: i16,
    /// Luck.
    pub luck: i16,
    /// Max HP, percent.
    pub hp_percent: u8,
    /// Max MP, percent.
    pub mp_percent: u8,
    /// Critical damage, percent on top of the base.
    pub critical_damage: u8,
    /// Precision points.
    pub precision: u8,
    /// Evasion points.
    pub evasion: u8,
    /// Perfect dodge points, 0.25% each (rare).
    pub perfect_dodge: u8,
    /// What it does in battle (damage against a race, an action set off on
    /// a hit…), as the engine reads it.
    pub passives: Vec<engine::Passive>,
    /// Items a foe of a race may leave besides its own drops (a butcher's
    /// cleaver that carves meat from beasts).
    pub bounties: Vec<Bounty>,
}

impl GearBonus {
    /// Whether it gives nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Its numbers by name (`strength`… `luck`, `hpPercent`, `mpPercent`,
    /// `criticalDamage`, `precision`, `evasion`, `perfectDodge`), the
    /// non-zero ones; an attribute the
    /// piece takes away is negative.
    #[must_use]
    pub fn stats(&self) -> Vec<(&'static str, i32)> {
        [
            ("strength", i32::from(self.strength)),
            ("dexterity", i32::from(self.dexterity)),
            ("agility", i32::from(self.agility)),
            ("vitality", i32::from(self.vitality)),
            ("magic", i32::from(self.magic)),
            ("spirit", i32::from(self.spirit)),
            ("luck", i32::from(self.luck)),
            ("hpPercent", i32::from(self.hp_percent)),
            ("mpPercent", i32::from(self.mp_percent)),
            ("criticalDamage", i32::from(self.critical_damage)),
            ("precision", i32::from(self.precision)),
            ("evasion", i32::from(self.evasion)),
            ("perfectDodge", i32::from(self.perfect_dodge)),
        ]
        .into_iter()
        .filter(|&(_, value)| value != 0)
        .collect()
    }

    /// Its attributes, in the game's order (Strength to Luck).
    #[must_use]
    pub fn attributes(&self) -> [i16; 7] {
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
}

/// Pieces that together give more (`content/world/sets.json`): worn all at
/// once, the set's bonus joins theirs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetDef {
    /// The pieces, at least two.
    pub pieces: Vec<EquipmentId>,
    /// What the whole set gives.
    pub bonus: GearBonus,
}

/// A piece of equipment. Who may wear it follows from its kind (weapon,
/// armor, shield) and the class's [`ClassDef`] gear; capes and accessories
/// fit anyone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EquipmentDef {
    /// Where it goes.
    pub slot: Slot,
    /// The base level needed to wear it (`PLAN.md`, Equipamento: 1, 3, 6,
    /// 10, 15, 21… and the special levels).
    pub level: u8,
    /// Its listed price in kalds: any shop buys it back for a fifth.
    pub price: u32,
    /// An armor piece's kind (head, chest, legs, feet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armor: Option<ArmorKind>,
    /// Weapon Attack (Atk): neutral blows and technics.
    #[serde(default)]
    pub attack: u16,
    /// Weapon Magic Attack (M.Atk): spells and elemental basic attacks.
    #[serde(default)]
    pub magic_attack: u16,
    /// Extra critical chance (weapons).
    #[serde(default)]
    pub critical_chance: u8,
    /// Armor defense.
    #[serde(default)]
    pub defense: u16,
    /// Armor magic defense.
    #[serde(default)]
    pub magic_defense: u16,
    /// Evasion points (light armor, bucklers).
    #[serde(default)]
    pub evasion: u8,
    /// What else it gives its wearer: attributes, max HP and MP, critical
    /// damage, precision and passives.
    #[serde(default, skip_serializing_if = "GearBonus::is_empty")]
    pub bonus: GearBonus,
    /// Extra damage dealt with an element, in percent (a cape that
    /// strengthens lightning).
    #[serde(default)]
    pub element_boost: BTreeMap<engine::Element, u8>,
    /// A weapon's kind (its size multipliers, the skills that need it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<engine::WeaponKind>,
    /// An enchanted weapon's (or ammunition's) element: the attack and the
    /// plain blows strike with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<engine::Element>,
    /// A shield's kind (shield skills need one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield: Option<ShieldKind>,
    /// How rare it is (its color).
    #[serde(default)]
    pub rarity: engine::Rarity,
}

impl EquipmentDef {
    /// Its numbers by name (`attack`, `magicAttack`, `defense`,
    /// `magicDefense`, `evasion`, `criticalChance`, `accuracy` and its
    /// bonus's, negative when it takes away), the non-zero ones. A weapon's
    /// `accuracy` is its kind's base hit ([`engine::WeaponKind::accuracy`]);
    /// the piece's own `evasion` and its bonus's are summed.
    #[must_use]
    pub fn stats(&self) -> BTreeMap<String, i32> {
        let mut stats: BTreeMap<String, i32> = BTreeMap::new();
        for (name, value) in self.own_stats().into_iter().chain(self.bonus.stats()) {
            *stats.entry(name.to_owned()).or_default() += value;
        }
        stats
    }

    /// Its own numbers (not its bonus's), the non-zero ones.
    fn own_stats(&self) -> Vec<(&'static str, i32)> {
        [
            ("attack", i32::from(self.attack)),
            ("magicAttack", i32::from(self.magic_attack)),
            ("defense", i32::from(self.defense)),
            ("magicDefense", i32::from(self.magic_defense)),
            ("evasion", i32::from(self.evasion)),
            ("criticalChance", i32::from(self.critical_chance)),
            (
                "accuracy",
                self.weapon.map_or(0, |kind| i32::from(kind.accuracy())),
            ),
        ]
        .into_iter()
        .filter(|&(_, value)| value != 0)
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Chance, EquipmentId, Slot};
    use crate::test_world::world;

    #[test]
    fn a_weapon_reports_its_kind_s_base_hit() {
        let world = world();
        let sword = &world.map.equipment[&EquipmentId::new("sword")];
        assert_eq!(
            sword.stats().get("accuracy"),
            sword.weapon.map(|kind| i32::from(kind.accuracy())).as_ref()
        );
        let armor = super::EquipmentDef {
            slot: Slot::Chest,
            weapon: None,
            ..sword.clone()
        };
        assert!(!armor.stats().contains_key("accuracy"));
    }

    fn chance(text: &str) -> Result<Chance, String> {
        Chance::try_from(text.to_owned())
    }

    #[test]
    fn a_chance_reads_whole_and_hundredth_percents_and_writes_them_back() {
        assert_eq!(chance("25%").map(Chance::basis_points), Ok(2_500));
        assert_eq!(chance("0.05%").map(Chance::basis_points), Ok(5));
        assert_eq!(chance("0.5%").map(Chance::basis_points), Ok(50));
        assert_eq!(chance("100%").map(Chance::basis_points), Ok(10_000));
        for text in ["25%", "0.05%", "0.5%", "100%", "12.34%"] {
            assert_eq!(chance(text).map(String::from).as_deref(), Ok(text));
        }
    }

    #[test]
    fn a_chance_outside_0_01_to_100_percent_or_too_precise_is_refused() {
        for text in ["0%", "101%", "0.001%", "25", "a%"] {
            assert!(chance(text).is_err(), "{text}");
        }
    }
}
