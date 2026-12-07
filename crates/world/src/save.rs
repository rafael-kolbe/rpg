//! What the server stores between sessions (`PLAN.md` §4, "Regras do arco"):
//! the account's shared [`Progress`] and one [`Save`] per [`GameMode`].

use std::collections::{BTreeMap, BTreeSet};

use crate::def::{Rank, Sky};

use engine::{BattleRecord, ItemId, Opening};
use serde::{Deserialize, Serialize};

use crate::World;
use crate::def::StoryEffect;
use crate::ids::{
    BoxId, DialogueId, EquipmentId, Flag, HeroId, MonsterId, MusicId, Position, QuestId,
    QuestItemId, ToolId,
};
use crate::progression;

/// Campaign (Story Mode) or Multiplayer (Online Mode).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    /// The single-player story; the only mode that advances [`Progress`].
    Campaign,
    /// Co-op; walks only where the Campaign has been.
    Multiplayer,
}

/// Story progress shared by both modes of an account. Only the Campaign
/// adds to it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Progress {
    /// Content version it was made with ([`crate::def::StartDef::epoch`]).
    #[serde(default)]
    pub epoch: u32,
    /// Story flags set so far.
    pub flags: BTreeSet<Flag>,
    /// Nodes the player has stood on.
    pub explored: BTreeSet<Position>,
    /// What the player's wiki shows. A Game Over does not take it back.
    #[serde(default)]
    pub known: Known,
    /// Unique items and equipment that already dropped for this account: they
    /// never drop again.
    #[serde(default)]
    pub uniques: Uniques,
}

/// Unique pieces that dropped for an account ([`Progress::uniques`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Uniques {
    /// Items.
    #[serde(default)]
    pub items: BTreeSet<ItemId>,
    /// Equipment.
    #[serde(default)]
    pub equipment: BTreeSet<EquipmentId>,
}

/// What the player has come to know ([`Progress::known`]): the player's
/// wiki lists only these (battle rules show from the start).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Known {
    /// Monsters fought at least once, won or lost.
    #[serde(default)]
    pub monsters: BTreeSet<MonsterId>,
    /// Items held or seen in a shop.
    #[serde(default)]
    pub items: BTreeSet<ItemId>,
    /// Weapons, armor and accessories held, worn or seen in a shop.
    #[serde(default)]
    pub equipment: BTreeSet<EquipmentId>,
    /// Loot held.
    #[serde(default)]
    pub loot: BTreeSet<crate::LootId>,
    /// Spells and technics a party member has known.
    #[serde(default)]
    pub actions: BTreeSet<engine::ActionId>,
    /// Story scenes and party conversations seen.
    #[serde(default)]
    pub dialogues: BTreeSet<DialogueId>,
}

/// The story flag that opens the Multiplayer; a later arc sets it.
pub const MULTIPLAYER_FLAG: &str = "multiplayer-unlocked";

impl Progress {
    /// No progress, for the world's current content.
    #[must_use]
    pub fn new(world: &World) -> Self {
        Self {
            epoch: world.map.start.epoch,
            ..Self::default()
        }
    }

    /// Whether it was made with the world's current content.
    #[must_use]
    pub fn is_current(&self, world: &World) -> bool {
        self.epoch == world.map.start.epoch
    }

    /// Whether `flag` is set.
    #[must_use]
    pub fn has(&self, flag: &Flag) -> bool {
        self.flags.contains(flag)
    }

    /// Whether the story has opened the Multiplayer.
    #[must_use]
    pub fn multiplayer_unlocked(&self) -> bool {
        self.has(&Flag::new(MULTIPLAYER_FLAG))
    }
}

/// One mode's game: where the player is and what the party carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Save {
    /// Content version it was made with ([`crate::def::StartDef::epoch`]).
    #[serde(default)]
    pub epoch: u32,
    /// Where the player stands.
    pub position: Position,
    /// Where a defeat sends the party back (the last Temple).
    pub temple: Position,
    /// The main point of the last town visited ([`crate::def::InstanceDef::hub`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_town: Option<Position>,
    /// The heroes, in battle order.
    pub party: Vec<HeroState>,
    /// Heroes who left the party, as they were, for when they come back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub benched: BTreeMap<HeroId, HeroState>,
    /// Items, by id (never zero).
    pub inventory: BTreeMap<ItemId, u16>,
    /// Weapons and armor not worn, by id (never zero).
    pub bag: BTreeMap<EquipmentId, u16>,
    /// Loot carried (only worth selling).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub loot: BTreeMap<crate::LootId, u16>,
    /// Tools carried for good.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tools: BTreeSet<ToolId>,
    /// Conversations of the party already seen (each plays once).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub banter_seen: BTreeSet<DialogueId>,
    /// The sky over the map (rain, night), as the story last set it.
    #[serde(default, skip_serializing_if = "Sky::is_clear")]
    pub sky: Sky,
    /// Quest items carried until a scene takes them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub quest_items: BTreeSet<QuestItemId>,
    /// Proofs of the hunt a board mission asks for, by how many: kept
    /// until a mission is handed in, so switching missions loses nothing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub proofs: BTreeMap<QuestItemId, u16>,
    /// Sealed boxes carried, by how many (never zero).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boxes: BTreeMap<BoxId, u16>,
    /// The Guild's board, drawn the first time it is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Board>,
    /// Money.
    pub kalds: u32,
    /// State of the random generator for encounters and drops.
    pub rng: u64,
    /// The battle under way, or a boss's next phase waiting behind the
    /// rewards. Resuming the game resumes it where it was, so leaving the
    /// page neither skips nor restarts a fight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle: Option<SavedBattle>,
    /// Guild rank, once registered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<Rank>,
    /// The campaign's next step (a Fluent message id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// Missions the story started, under way, and their progress.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quests: BTreeMap<QuestId, u16>,
    /// Missions completed.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub quests_done: BTreeSet<QuestId>,
    /// Scenes waiting to play once the screen is free (a mission's scene
    /// reached during a battle).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queued: Vec<DialogueId>,
    /// The Campaign's last auto save: where a Game Over sends the player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<Box<Checkpoint>>,
}

/// The Guild's board: missions of one rank, each with its pay drawn when
/// it was posted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// The rank it was drawn for; a new rank draws it anew.
    pub rank: Rank,
    /// The missions posted.
    pub postings: Vec<Posting>,
    /// The one under way, if any: only it drops its proofs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<QuestId>,
}

/// A mission on the board and what handing it in pays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Posting {
    /// The mission.
    pub quest: QuestId,
    /// The kalds.
    pub kalds: u32,
    /// The piece, from Silver on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment: Option<EquipmentId>,
}

/// A moment the Campaign can return to: the save and the story as they were.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Checkpoint {
    /// The save (without its own checkpoint).
    pub save: Save,
    /// The story progress.
    pub progress: Progress,
}

/// A battle the game owes the player: enough to rebuild it exactly where it
/// was (the party's HP, MP and items at its start are those of the save,
/// which only change when the battle ends).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedBattle {
    /// The enemies.
    pub monsters: Vec<MonsterId>,
    /// Set on victory (a fixed fight).
    pub flag: Option<Flag>,
    /// Its own music, over the place's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<MusicId>,
    /// Story effects of winning.
    pub on_win: Vec<StoryEffect>,
    /// Story effects of running away (an escape on offer).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_escape: Vec<StoryEffect>,
    /// What winning lets the party gather for a mission, and how much.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gathered: Option<(QuestId, u16)>,
    /// How it opens.
    pub opening: Opening,
    /// Seed of the battle.
    pub seed: u64,
    /// What happened so far. A record the engine no longer reads leaves
    /// the battle to start over, never the save unreadable.
    #[serde(default, deserialize_with = "record_or_fresh")]
    pub record: BattleRecord,
}

fn record_or_fresh<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BattleRecord, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Readable(BattleRecord),
        Outdated(serde::de::IgnoredAny),
    }
    Ok(match Stored::deserialize(deserializer)? {
        Stored::Readable(record) => record,
        Stored::Outdated(_) => BattleRecord::default(),
    })
}

/// A hero's growth and condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HeroState {
    /// Which hero.
    pub hero: HeroId,
    /// Level.
    pub level: u8,
    /// Experience toward the next level.
    pub xp: u32,
    /// Current HP (at least 1 outside battle).
    pub hp: u32,
    /// Current MP.
    pub mp: u16,
    /// What it wears, by slot.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gear: BTreeMap<crate::def::Slot, EquipmentId>,
    /// A guest: fights on its own AI; the player does not command it, nor
    /// changes its gear or skills.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub guest: bool,
    /// A guest's skills for this stay, each at level 1: set when it joins,
    /// never raised.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guest_skills: Vec<engine::ActionId>,
    /// Its Mastery: level, experience, skills.
    #[serde(default)]
    pub mastery: crate::mastery::HeroMastery,
    /// Ticks left of a night at the inn ([`engine::StatusKind::WellRested`]),
    /// spent only in battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub well_rested: Option<u16>,
}

impl Save {
    /// Whether it was made with the world's current content.
    #[must_use]
    pub fn is_current(&self, world: &World) -> bool {
        self.epoch == world.map.start.epoch
    }

    /// A new game, from `content/world/start.json`, with `seed` for the
    /// random generator.
    #[must_use]
    pub fn new(world: &World, seed: u64) -> Self {
        let start = &world.map.start;
        let mut save = Self {
            epoch: start.epoch,
            position: start.position.clone(),
            temple: start.position.clone(),
            last_town: None,
            party: Vec::new(),
            benched: BTreeMap::new(),
            inventory: start.inventory.clone(),
            bag: BTreeMap::new(),
            loot: BTreeMap::new(),
            tools: BTreeSet::new(),
            quest_items: BTreeSet::new(),
            proofs: BTreeMap::new(),
            boxes: BTreeMap::new(),
            board: None,
            banter_seen: BTreeSet::new(),
            sky: Sky::Clear,
            kalds: start.kalds,
            rng: seed,
            battle: None,
            rank: None,
            objective: None,
            quests: BTreeMap::new(),
            quests_done: BTreeSet::new(),
            queued: Vec::new(),
            checkpoint: None,
        };
        for hero in &start.party {
            save.party.push(HeroState::new(world, hero, 1));
        }
        save
    }
}

impl HeroState {
    /// A hero at `level`, healthy, in its starting gear.
    #[must_use]
    pub fn new(world: &World, hero: &HeroId, level: u8) -> Self {
        let def = world.map.heroes.get(hero);
        let mut state = Self {
            hero: hero.clone(),
            level,
            xp: 0,
            hp: 0,
            mp: 0,
            gear: def.map_or_else(BTreeMap::new, |def| def.gear.clone()),
            guest: false,
            guest_skills: Vec::new(),
            mastery: crate::mastery::HeroMastery::default(),
            well_rested: None,
        };
        if let Some(def) = def {
            state.mastery.level = def.mastery.level;
            for raise in &def.mastery.skills {
                state
                    .mastery
                    .skills
                    .entry(raise.skill.clone())
                    .or_default()
                    .push(raise.pick);
            }
        }
        if let Some(stats) = world.hero_stats(&state) {
            state.hp = stats.max_hp;
            state.mp = stats.max_mp;
        }
        state
    }

    /// Restores HP and MP to full.
    pub fn heal(&mut self, world: &World) {
        if let Some(stats) = world.hero_stats(self) {
            self.hp = stats.max_hp;
            self.mp = stats.max_mp;
        }
    }

    /// Adds experience; returns the levels gained. HP and MP grow by what
    /// the new levels add.
    pub fn gain_xp(&mut self, world: &World, xp: u32) -> u8 {
        let before = world.hero_stats(self);
        self.mastery.gain_xp(xp);
        let (level, progress) = progression::add_xp(self.level, self.xp, xp);
        let gained = level - self.level;
        self.level = level;
        self.xp = progress;
        if let (Some(before), Some(after)) = (before, world.hero_stats(self)) {
            self.hp = self
                .hp
                .saturating_add(after.max_hp.saturating_sub(before.max_hp));
            self.mp = self
                .mp
                .saturating_add(after.max_mp.saturating_sub(before.max_mp));
        }
        gained
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_battle_record_the_engine_no_longer_reads_starts_the_battle_over() {
        let json = serde_json::json!({
            "monsters": ["goblin"],
            "flag": null,
            "onWin": [],
            "opening": "normal",
            "seed": 7,
            "record": {"ticks": 40, "commands": [{"tick": 3}]}
        });

        let battle: SavedBattle = serde_json::from_value(json).unwrap();

        assert_eq!(battle.record, BattleRecord::default());
    }
}
