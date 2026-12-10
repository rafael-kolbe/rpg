//! A game in progress: the player's commands outside battle, the scene on
//! screen, the battles it asks the server to run, and what winning or
//! losing them does.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use engine::{BattleRecord, BattleSetup, Effect, Encounter, ItemId, Opening, Outcome, Rarity, Rng};
use serde::{Deserialize, Serialize};

use crate::World;
use crate::def::Slot;
use crate::def::{
    Condition, EncounterGroup, NodeDef, NodeKind, QuestGoal, Rank, StoryEffect, TrailDef,
};
use crate::ids::{
    BoxId, DialogueId, EquipmentId, Flag, MonsterId, MusicId, NodeId, Position, QuestId,
    QuestItemId, ShopId, ToolId,
};
use crate::save::{Board, Checkpoint, GameMode, HeroState, Posting, Progress, Save, SavedBattle};

/// Chance that a random encounter is an enemy ambush, in percent.
const ENEMY_AMBUSH_PERCENT: u8 = 5;
/// Chance that the player's ambush on a fixed fight works, in percent.
const PARTY_AMBUSH_PERCENT: u8 = 20;
/// Most heroes in the party.
pub const MAX_PARTY: usize = 4;
/// Most enemies a trail throws at a party of up to this size.
const BASE_ENEMIES: usize = 3;
/// Chance that a place's Elite takes the place of one of a fight's group.
const ELITE_PERCENT: u8 = 5;
/// Most units of one item the bag holds.
const MAX_STACK: u16 = 99;
/// Missions on the Guild's board at a time.
const BOARD_SIZE: usize = 5;
/// What a closed trail with nothing more specific to say answers.
const WAY_CLOSED: &str = "notice-way-closed";

/// What the player does outside battle.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum GameCommand {
    /// Walks a trail to a neighboring node.
    Move {
        /// The node at the other end.
        node: NodeId,
    },
    /// Uses the current node: talk, open, fight, enter, shop, rest.
    Interact {
        /// On a fixed fight: try to ambush it.
        #[serde(default)]
        ambush: bool,
    },
    /// Looks around the current node, whatever it offers: a party talk not
    /// seen yet, or Tauryen's next thought.
    Look,
    /// Opens the missions posted where the player stands (the Guild).
    Board,
    /// Looks for the monsters of the trails around the current node and
    /// tries to catch them unaware: a battle with a chance of a party ambush,
    /// never an enemy one, and never a boss.
    Ambush,
    /// Next dialogue line; closes a notice, the rewards, a shop.
    Next,
    /// Picks a dialogue answer.
    Choose {
        /// Index of the answer.
        index: u8,
    },
    /// Buys from the open shop.
    Buy {
        /// What.
        good: ShopGood,
        /// How many.
        count: u16,
    },
    /// Sells to the open shop, for half its price there.
    Sell {
        /// What.
        good: ShopGood,
        /// How many.
        count: u16,
    },
    /// Puts on a weapon or armor from the bag (`None` takes it off).
    Equip {
        /// Party index of the hero.
        hero: u8,
        /// Weapon or armor.
        slot: Slot,
        /// The piece, from the bag.
        id: Option<EquipmentId>,
    },
    /// Uses a potion or ether outside battle.
    UseItem {
        /// The item.
        item: ItemId,
        /// Party index of the hero.
        hero: u8,
    },
    /// Makes a mission of the board on screen the one under way; the one
    /// before stops, its proofs kept.
    AcceptQuest {
        /// The mission.
        quest: QuestId,
    },
    /// Hands in the board mission under way once its proofs are all
    /// carried: they are given up, and the posting's pay comes.
    HandIn,
    /// Opens a sealed box the party carries.
    OpenBox {
        /// The box.
        id: BoxId,
    },
    /// Spends Mastery points: raises a hero's skill one level, with one of
    /// the options of that level.
    RaiseSkill {
        /// Party index of the hero.
        hero: u8,
        /// The skill.
        skill: crate::SkillId,
        /// Which option of the level (0 for the first).
        #[serde(default)]
        pick: u8,
    },
    /// At a class trainer: pays to take back every Mastery point of a hero.
    ResetMastery {
        /// Party index of the hero.
        hero: u8,
    },
}

/// Something a shop trades.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ShopGood {
    /// An item.
    Item {
        /// Which.
        id: ItemId,
    },
    /// A weapon or armor.
    Equipment {
        /// Which.
        id: EquipmentId,
    },
    /// A tool: bought once, never sold.
    Tool {
        /// Which.
        id: ToolId,
    },
    /// Loot: never bought, only sold.
    Loot {
        /// Which.
        id: crate::LootId,
    },
}

/// Why a command was refused; nothing changed.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum GameError {
    /// The current scene does not take this command.
    #[error("not now")]
    Busy,
    /// No such node here, or it is hidden.
    #[error("no such node")]
    NoSuchNode,
    /// No trail joins the two nodes.
    #[error("no trail")]
    NoTrail,
    /// Multiplayer cannot go where the Campaign has not been.
    #[error("barrier")]
    Barrier,
    /// The node has nothing to do (an empty chest, a won fight).
    #[error("nothing here")]
    NothingHere,
    /// No trail around the node has monsters to ambush.
    #[error("no monsters")]
    NoMonsters,
    /// No such dialogue answer.
    #[error("no such choice")]
    NoSuchChoice,
    /// The shop does not trade it.
    #[error("not for sale")]
    NotForSale,
    /// Not enough money.
    #[error("not enough kalds")]
    NotEnoughKalds,
    /// Not in the bag (or not enough of it).
    #[error("not owned")]
    NotOwned,
    /// Wrong slot or class.
    #[error("cannot equip")]
    CannotEquip,
    /// The item does nothing outside battle.
    #[error("not usable here")]
    NotUsableHere,
    /// No such party member.
    #[error("no such hero")]
    NoSuchHero,
    /// The bag holds at most 99 of an item.
    #[error("bag full")]
    BagFull,
    /// The mission is not on the board.
    #[error("not on the board")]
    NotOnBoard,
    /// The player has no Guild rank yet.
    #[error("not registered")]
    Unregistered,
    /// Already the mission under way.
    #[error("mission already taken")]
    QuestTaken,
    /// The mission's proofs are not all carried.
    #[error("proofs missing")]
    ProofsMissing,
    /// The place does not open yet.
    #[error("closed")]
    Sealed,
    /// Not a skill of the hero's class.
    #[error("unknown skill")]
    UnknownSkill,
    /// The skill is at its highest level.
    #[error("skill at its highest level")]
    SkillAtMax,
    /// A skill it needs is not high enough.
    #[error("prerequisites missing")]
    Prerequisites,
    /// Not enough Mastery points.
    #[error("not enough Mastery points")]
    NoPoints,
    /// This trainer trains other classes.
    #[error("not trained here")]
    NotTrainedHere,
    /// The hero's base level is below the piece's.
    #[error("level too low")]
    LevelTooLow,
    /// A two-handed weapon leaves no hand for a shield.
    #[error("hands full")]
    HandsFull,
    /// A guest keeps its own gear and skills: the player does not change
    /// them.
    #[error("a guest")]
    Guest,
}

impl From<crate::mastery::RaiseError> for GameError {
    fn from(error: crate::mastery::RaiseError) -> Self {
        use crate::mastery::RaiseError as R;
        match error {
            R::UnknownSkill => Self::UnknownSkill,
            R::AtMax => Self::SkillAtMax,
            R::NoSuchChoice => Self::NoSuchChoice,
            R::Prerequisites => Self::Prerequisites,
            R::NoPoints => Self::NoPoints,
        }
    }
}

/// Takes `count` of `key` out of `stock`, dropping it when none is left.
fn take<K: Ord>(stock: &mut BTreeMap<K, u16>, key: &K, count: u16) {
    if let Some(held) = stock.get_mut(key) {
        *held = held.saturating_sub(count);
        if *held == 0 {
            stock.remove(key);
        }
    }
}

/// Kalds a trainer asks to reset a hero's Mastery Tree.
pub const RESET_PRICE: u32 = 500;

/// How a party member leaves a battle: what the game keeps of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroAfter {
    /// HP left (0 when knocked out).
    pub hp: u32,
    /// MP left.
    pub mp: u16,
    /// Ticks left of a night at the inn; none once it ended.
    pub well_rested: Option<u16>,
}

impl HeroAfter {
    /// How `combatant` ends its battle.
    #[must_use]
    pub fn of(combatant: &engine::Combatant) -> Self {
        Self {
            hp: combatant.hp(),
            mp: combatant.mp(),
            well_rested: combatant.well_rested(),
        }
    }
}

/// A battle the server must run, then report with [`Game::finish_battle`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleOrder {
    /// Fighters and definitions.
    pub setup: BattleSetup,
    /// Seed of the battle.
    pub seed: u64,
    /// What already happened in it (empty for a new battle): replay it with
    /// [`engine::Battle::replay`].
    pub record: BattleRecord,
}

/// Who a battle is against, the flag winning sets (a fixed fight) and its
/// own music.
pub(crate) struct Fight {
    monsters: Vec<MonsterId>,
    flag: Option<Flag>,
    music: Option<MusicId>,
}

/// What follows a battle: winning (and what it lets the party gather), or
/// running when a foe offers it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Aftermath {
    on_win: Vec<StoryEffect>,
    on_escape: Vec<StoryEffect>,
    gathered: Option<(QuestId, u16)>,
}

/// What a won battle gave.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rewards {
    /// Experience for each standing hero.
    pub xp: u32,
    /// Money.
    pub kalds: u32,
    /// Dropped items.
    pub items: BTreeMap<ItemId, u16>,
    /// Heroes who reached a new level.
    pub level_ups: Vec<LevelUp>,
    /// Missions this battle completed (their pay is in `kalds`).
    pub quests_done: Vec<QuestId>,
    /// What the party gathered for a mission, and how much.
    pub gathered: Vec<(QuestId, u16)>,
    /// Weapons and armor dropped.
    pub equipment: Vec<EquipmentId>,
    /// Quest items the fallen left.
    pub quest_items: Vec<QuestItemId>,
    /// Loot dropped (only worth selling).
    pub loot: BTreeMap<crate::LootId, u16>,
    /// What collecting missions got: the item, and how many.
    pub collected: Vec<(QuestItemId, u16)>,
    /// Sealed boxes the missions completed paid.
    pub boxes: Vec<BoxId>,
}

/// A hero's new level after a battle.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelUp {
    /// The hero.
    pub hero: crate::HeroId,
    /// The new level, when the base level rose.
    pub level: Option<u8>,
    /// The new Mastery level, when it rose (points to spend).
    pub mastery: Option<u8>,
}

/// What a chest, a sealed box or a mission handed in gives.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Loot {
    /// Items.
    pub items: BTreeMap<ItemId, u16>,
    /// Weapons and armor.
    pub equipment: Vec<EquipmentId>,
    /// Money.
    pub kalds: u32,
}

/// What is on screen, and so which commands make sense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Scene {
    /// Walking the instance map.
    Map,
    /// A dialogue at line `line` (0-based).
    Dialogue { dialogue: DialogueId, line: usize },
    /// A shop window.
    Shop { shop: ShopId },
    /// A class trainer's window.
    Trainer { classes: Vec<crate::ClassId> },
    /// The server is running the save's battle ([`Save::battle`]).
    Battle,
    /// The rewards of a won battle. The win's story effects are already
    /// applied, except a follow-up battle, which waits in [`Save::battle`]
    /// and starts on [`GameCommand::Next`]; otherwise closing the rewards
    /// plays the node's arrival scene, if due (after a random encounter on
    /// the way, or a boss's aftermath).
    Victory { rewards: Rewards },
    /// Beaten in the Multiplayer: back at the Temple.
    Defeat,
    /// Beaten in the Campaign: back to the last auto save.
    GameOver,
    /// Healed at a Temple.
    Rested,
    /// A night at an inn: healed and well rested.
    Slept,
    /// Opened a chest or a sealed box.
    Found(Loot),
    /// A closed trail's reminder (a Fluent message id).
    Notice(String),
    /// Tauryen's thoughts at a place (Fluent message ids), read in order;
    /// `line` is the one on screen.
    Thought { lines: Vec<String>, line: usize },
    /// The Guild's board ([`Save::board`]).
    Board,
    /// A board mission handed in, and what it paid.
    Paid { quest: QuestId, loot: Loot },
}

/// A player's game in one mode.
#[derive(Debug, Clone)]
pub struct Game {
    pub(crate) world: Arc<World>,
    pub(crate) mode: GameMode,
    pub(crate) progress: Progress,
    pub(crate) save: Save,
    pub(crate) scene: Scene,
    rng: Rng,
    /// Rare foes that fell and are not back yet, for every player (the
    /// server's word; when they come back is the server's alone).
    gone_rares: BTreeSet<MonsterId>,
    /// Rare foes this game felled, for the server to note.
    fallen_rares: Vec<MonsterId>,
}

impl Game {
    /// Resumes a saved game on the map. A fresh Campaign save explores its
    /// starting node and plays its arrival scene. A save with a battle owed
    /// resumes in that battle: start it with [`Game::battle_order`].
    #[must_use]
    pub fn new(world: Arc<World>, mode: GameMode, progress: Progress, save: Save) -> Self {
        let rng = Rng::new(save.rng);
        let mut game = Self {
            world,
            mode,
            progress,
            save,
            scene: Scene::Map,
            rng,
            gone_rares: BTreeSet::new(),
            fallen_rares: Vec::new(),
        };
        game.come_back_from_lost_places();
        // Only the story's missions count up; the board's live on the board.
        let world = Arc::clone(&game.world);
        game.save
            .quests
            .retain(|quest, _| world.map.quests.get(quest).is_some_and(|def| !def.board));
        game.explore();
        game.recall_scenes();
        game.learn();
        if game.save.battle.is_some() {
            game.scene = Scene::Battle;
        } else {
            game.arrive();
        }
        if game.save.checkpoint.is_none() {
            game.autosave();
        }
        game
    }

    /// Where spells, technics and items sit in the battle menus.
    #[must_use]
    pub fn menu(&self) -> &engine::MenuOrder {
        &self.world.menu
    }

    /// The mode.
    #[must_use]
    pub fn mode(&self) -> GameMode {
        self.mode
    }

    /// The shared progress, to store (changes only in the Campaign).
    #[must_use]
    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// This mode's save, to store.
    #[must_use]
    pub fn save(&self) -> Save {
        Save {
            rng: self.rng.state(),
            ..self.save.clone()
        }
    }

    /// Whether a battle is waiting for [`Game::finish_battle`].
    #[must_use]
    pub fn in_battle(&self) -> bool {
        self.scene == Scene::Battle
    }

    /// The battle the server must run now, if any: the one [`Game::act`]
    /// just ordered, or the one a resumed game owes. The same save always
    /// gives the same battle.
    #[must_use]
    pub fn battle_order(&self) -> Option<BattleOrder> {
        let battle = self.save.battle.as_ref().filter(|_| self.in_battle())?;
        let party = self
            .save
            .party
            .iter()
            .filter_map(|hero| self.world.hero_setup(hero))
            .collect();
        let enemies: Vec<_> = battle
            .monsters
            .iter()
            .filter_map(|monster| self.world.monster_setup(monster))
            .collect();
        let setup = BattleSetup {
            encounter: Encounter {
                forms: self.world.forms_for(&enemies),
                opening: battle.opening,
                inventory: self.save.inventory.clone(),
                party,
                enemies,
            },
            actions: self.world.actions.clone(),
            items: self.world.items.clone(),
        };
        Some(BattleOrder {
            setup,
            seed: battle.seed,
            record: battle.record.clone(),
        })
    }

    /// Keeps how far the running battle went, so a resumed game picks it up
    /// there. Ignored when no battle is running.
    pub fn record_battle(&mut self, record: BattleRecord) {
        if let Some(battle) = self
            .save
            .battle
            .as_mut()
            .filter(|_| self.scene == Scene::Battle)
        {
            battle.record = record;
        }
    }

    /// Carries out a command. `Ok(Some(order))` means a battle starts: run
    /// it and report with [`Game::finish_battle`].
    ///
    /// # Errors
    ///
    /// [`GameError`] when the command makes no sense now; nothing changes.
    pub fn act(&mut self, command: GameCommand) -> Result<Option<BattleOrder>, GameError> {
        let done = self.command(command);
        self.learn();
        done
    }

    /// Fills in the scenes an account played before they were noted: a
    /// scene that set a flag the account has, and the party conversations
    /// this save has had. Only while none is noted, so it runs once.
    fn recall_scenes(&mut self) {
        let known = &mut self.progress.known;
        if !known.dialogues.is_empty() {
            return;
        }
        let flags = &self.progress.flags;
        let played = self.world.map.dialogues.iter().filter(|(_, def)| {
            def.effects
                .iter()
                .chain(def.choices.iter().flat_map(|choice| &choice.effects))
                .any(|effect| matches!(effect, StoryEffect::SetFlag { flag } if flags.contains(flag)))
        });
        known.dialogues.extend(played.map(|(id, _)| id.clone()));
        known
            .dialogues
            .extend(self.save.banter_seen.iter().cloned());
    }

    /// Notes for the player's wiki what the party holds, wears and knows,
    /// what the open shop sells and the scene on screen.
    fn learn(&mut self) {
        let world = Arc::clone(&self.world);
        let known = &mut self.progress.known;
        known.items.extend(
            self.save
                .inventory
                .iter()
                .filter(|&(_, &count)| count > 0)
                .map(|(item, _)| item.clone()),
        );
        known.equipment.extend(self.save.bag.keys().cloned());
        known.loot.extend(self.save.loot.keys().cloned());
        for hero in &self.save.party {
            known.equipment.extend(hero.gear.values().cloned());
            let class = world
                .map
                .heroes
                .get(&hero.hero)
                .and_then(|def| world.map.classes.get(&def.class));
            if let Some(class) = class {
                known.actions.insert(class.attack.clone());
                known.actions.extend(world.hero_skills(hero).into_keys());
            }
        }
        if let Scene::Dialogue { dialogue, .. } = &self.scene {
            known.dialogues.insert(dialogue.clone());
        }
        if let Scene::Shop { shop } = &self.scene
            && let Some(shop) = world.map.shops.get(shop)
        {
            known.items.extend(shop.items.iter().cloned());
            known.equipment.extend(shop.equipment.iter().cloned());
        }
    }

    fn command(&mut self, command: GameCommand) -> Result<Option<BattleOrder>, GameError> {
        match command {
            GameCommand::Move { node } => self.walk(&node),
            GameCommand::Interact { ambush } => match self.interact(ambush) {
                Err(GameError::NothingHere) => self.look().map(|()| None),
                done => done,
            },
            GameCommand::Ambush => self.ambush_here(),
            GameCommand::Look => {
                self.require_map()?;
                self.look().map(|()| None)
            }
            GameCommand::Board => self.open_board().map(|()| None),
            GameCommand::Next => self.next(),
            GameCommand::Choose { index } => self.choose(index),
            GameCommand::Buy { good, count } => self.buy(&good, count).map(|()| None),
            GameCommand::Sell { good, count } => self.sell(&good, count).map(|()| None),
            GameCommand::Equip { hero, slot, id } => self.equip(hero, slot, id).map(|()| None),
            GameCommand::UseItem { item, hero } => self.use_item(&item, hero).map(|()| None),
            GameCommand::AcceptQuest { quest } => self.accept_quest(&quest).map(|()| None),
            GameCommand::HandIn => self.hand_in().map(|()| None),
            GameCommand::OpenBox { id } => self.open_box(&id).map(|()| None),
            GameCommand::RaiseSkill { hero, skill, pick } => {
                self.raise_skill(hero, &skill, pick).map(|()| None)
            }
            GameCommand::ResetMastery { hero } => self.reset_mastery(hero).map(|()| None),
        }
    }

    /// Spends Mastery points on a hero's skill, outside a battle.
    fn raise_skill(&mut self, hero: u8, skill: &crate::SkillId, pick: u8) -> Result<(), GameError> {
        if !matches!(
            self.scene,
            Scene::Map | Scene::Shop { .. } | Scene::Trainer { .. }
        ) {
            return Err(GameError::Busy);
        }
        let world = Arc::clone(&self.world);
        let state = self
            .save
            .party
            .get_mut(usize::from(hero))
            .ok_or(GameError::NoSuchHero)?;
        if state.guest {
            return Err(GameError::Guest);
        }
        let tree = world.tree_of(state).ok_or(GameError::NoSuchHero)?;
        state
            .mastery
            .raise(tree, skill, pick)
            .map_err(GameError::from)?;
        world.fit_pools(state);
        Ok(())
    }

    /// The trainer on screen takes back every Mastery point of a hero of its
    /// classes, for [`RESET_PRICE`].
    fn reset_mastery(&mut self, hero: u8) -> Result<(), GameError> {
        let Scene::Trainer { classes } = &self.scene else {
            return Err(GameError::Busy);
        };
        let index = usize::from(hero);
        let state = self.save.party.get(index).ok_or(GameError::NoSuchHero)?;
        let class = self.world.map.heroes.get(&state.hero).map(|def| &def.class);
        if state.guest || !class.is_some_and(|class| classes.contains(class)) {
            return Err(GameError::NotTrainedHere);
        }
        if self.save.kalds < RESET_PRICE {
            return Err(GameError::NotEnoughKalds);
        }
        self.save.kalds -= RESET_PRICE;
        let world = Arc::clone(&self.world);
        let state = &mut self.save.party[index];
        state.mastery.reset();
        world.fit_pools(state);
        Ok(())
    }

    /// Applies the end of the battle [`Game::act`] ordered: who won, how
    /// each party member left it (in party order), the inventory as it ended,
    /// and the enemies (by position) that fled: they give nothing. Ignored
    /// when no battle was ordered.
    pub fn finish_battle(
        &mut self,
        outcome: Outcome,
        party: &[HeroAfter],
        inventory: &BTreeMap<ItemId, u16>,
        fled: &[usize],
    ) {
        self.settle_battle(outcome, party, inventory, fled);
        self.learn();
    }

    fn settle_battle(
        &mut self,
        outcome: Outcome,
        party: &[HeroAfter],
        inventory: &BTreeMap<ItemId, u16>,
        fled: &[usize],
    ) {
        if !self.in_battle() {
            return;
        }
        self.scene = Scene::Map;
        let Some(battle) = self.save.battle.take() else {
            return;
        };
        self.save.inventory = inventory
            .iter()
            .filter(|&(_, &count)| count > 0)
            .map(|(item, &count)| (item.clone(), count))
            .collect();
        match outcome {
            Outcome::Defeat => self.defeat(),
            Outcome::Escaped => self.escaped(&battle, party),
            Outcome::Victory => {
                let mut battle = battle;
                battle.monsters = battle
                    .monsters
                    .into_iter()
                    .enumerate()
                    .filter(|(index, _)| !fled.contains(index))
                    .map(|(_, monster)| monster)
                    .collect();
                self.victory(battle, party);
            }
        }
    }

    // --- map ---------------------------------------------------------------

    pub(crate) fn holds(&self, condition: &Condition) -> bool {
        condition
            .requires
            .iter()
            .all(|flag| self.progress.has(flag))
            && !condition.forbids.iter().any(|flag| self.progress.has(flag))
            && condition
                .tools
                .iter()
                .all(|tool| self.save.tools.contains(tool))
            && condition
                .party
                .iter()
                .all(|hero| self.save.party.iter().any(|member| &member.hero == hero))
    }

    /// The node at `position`, when it exists for the story so far.
    /// The node at `position`, open or not: a closed one still shows on the
    /// map (its way in drawn red).
    pub(crate) fn node_at(&self, position: &Position) -> Option<&NodeDef> {
        self.world
            .map
            .instances
            .get(&position.instance)?
            .nodes
            .get(&position.node)
    }

    /// Whether the node at `position` can be entered for the story so far.
    pub(crate) fn node_open(&self, position: &Position) -> bool {
        self.node_at(position)
            .is_some_and(|node| self.holds(&node.when))
    }

    fn here(&self) -> Option<&NodeDef> {
        self.node_at(&self.save.position)
    }

    fn trail(&self, a: &NodeId, b: &NodeId) -> Option<&TrailDef> {
        self.world
            .map
            .instances
            .get(&self.save.position.instance)?
            .trails
            .iter()
            .find(|t| (&t.a == a && &t.b == b) || (&t.a == b && &t.b == a))
    }

    /// Whether a trail of the current instance is open for the story so far:
    /// its own condition, and both of its ends open.
    pub(crate) fn trail_open(&self, trail: &TrailDef) -> bool {
        let end = |node: &NodeId| Position {
            instance: self.save.position.instance.clone(),
            node: node.clone(),
        };
        self.holds(&trail.when) && self.node_open(&end(&trail.a)) && self.node_open(&end(&trail.b))
    }

    /// What a closed trail answers when tried: the tool the party lacks,
    /// else its own scene or notice (what comes first in the story), else
    /// that the way is closed for now.
    fn closed_answer(&self, trail: &TrailDef) -> Scene {
        if let Some(tool) = trail
            .when
            .tools
            .iter()
            .find(|tool| !self.save.tools.contains(*tool))
        {
            return Scene::Notice(format!("tool-{tool}.needed"));
        }
        match (&trail.closed_scene, &trail.closed_notice) {
            (Some(dialogue), _) => Scene::Dialogue {
                dialogue: dialogue.clone(),
                line: 0,
            },
            (None, Some(notice)) => Scene::Notice(notice.clone()),
            (None, None) => Scene::Notice(WAY_CLOSED.to_owned()),
        }
    }

    fn explore(&mut self) {
        if self.mode == GameMode::Campaign {
            self.progress.explored.insert(self.save.position.clone());
        }
        let instance = &self.save.position.instance;
        if let Some(hub) = self
            .world
            .map
            .instances
            .get(instance)
            .and_then(|def| def.hub.clone())
        {
            self.save.last_town = Some(Position {
                instance: instance.clone(),
                node: hub,
            });
        }
    }

    /// A save left where the content no longer has a place (a node moved
    /// away) goes back to the last town's main point, or to the start: the
    /// story and the party stay as they were.
    fn come_back_from_lost_places(&mut self) {
        let fallback = self
            .save
            .last_town
            .clone()
            .filter(|town| self.node_at(town).is_some())
            .unwrap_or_else(|| self.world.map.start.position.clone());
        if self.node_at(&self.save.position).is_none() {
            self.save.position = fallback.clone();
            self.save.battle = None;
        }
        if self.node_at(&self.save.temple).is_none() {
            self.save.temple = fallback;
        }
    }

    fn set_flag(&mut self, flag: &Flag) {
        if self.mode == GameMode::Campaign {
            self.progress.flags.insert(flag.clone());
        }
    }

    /// Plays a scene waiting in line, the current node's arrival scene if
    /// its time has come, or else a conversation of the party here not seen
    /// yet whose moment it is (who is in the party, the story's flags): the
    /// party talks as it passes, once a save, without the player asking.
    fn arrive(&mut self) {
        if self.mode != GameMode::Campaign {
            return;
        }
        if !self.save.queued.is_empty() {
            let dialogue = self.save.queued.remove(0);
            self.scene = Scene::Dialogue { dialogue, line: 0 };
            return;
        }
        let event = self
            .here()
            .and_then(|node| self.arrival_event(node))
            .map(|event| event.dialogue.clone());
        if let Some(dialogue) = event {
            self.scene = Scene::Dialogue { dialogue, line: 0 };
            return;
        }
        let talk = self.here().and_then(|node| {
            node.banter
                .iter()
                .find(|talk| {
                    !self.save.banter_seen.contains(&talk.dialogue) && self.holds(&talk.when)
                })
                .map(|talk| talk.dialogue.clone())
        });
        if let Some(dialogue) = talk {
            self.save.banter_seen.insert(dialogue.clone());
            self.scene = Scene::Dialogue { dialogue, line: 0 };
        }
    }

    fn require_map(&self) -> Result<(), GameError> {
        if self.scene == Scene::Map {
            Ok(())
        } else {
            Err(GameError::Busy)
        }
    }

    /// The rare foes that fell and are not back yet, for every player: they
    /// cannot be met until the server says otherwise.
    pub fn set_gone_rares(&mut self, gone: BTreeSet<MonsterId>) {
        self.gone_rares = gone;
    }

    /// The rare foes this game felled since the last call: the server
    /// draws when each comes back, on the first fall only.
    pub fn take_fallen_rares(&mut self) -> Vec<MonsterId> {
        std::mem::take(&mut self.fallen_rares)
    }

    fn walk(&mut self, to: &NodeId) -> Result<Option<BattleOrder>, GameError> {
        self.require_map()?;
        let target = Position {
            instance: self.save.position.instance.clone(),
            node: to.clone(),
        };
        if self.node_at(&target).is_none() {
            return Err(GameError::NoSuchNode);
        }
        let trail = self
            .trail(&self.save.position.node, to)
            .ok_or(GameError::NoTrail)?;
        if !self.trail_open(trail) {
            self.scene = self.closed_answer(trail);
            return Ok(None);
        }
        if self.mode == GameMode::Multiplayer && !self.progress.explored.contains(&target) {
            return Err(GameError::Barrier);
        }
        let (chance, groups) = (trail.chance, trail.encounters.clone());
        // Saved one step before a boss ambush: a Game Over leaves the player
        // free to rest and train before walking in again.
        if self.boss_ambush_at(&target) {
            self.autosave();
        }
        self.save.position = target;
        self.explore();

        let most = BASE_ENEMIES.max(self.save.party.len());
        let fitting: Vec<EncounterGroup> = groups
            .into_iter()
            .filter(|group| group.monsters.len() <= most && self.holds(&group.when))
            .collect();
        if let Some(rare) = self.rare_met_here() {
            let mut monsters = self.draw(&fitting).cloned().unwrap_or_default();
            self.put_in(&mut monsters, rare);
            return Ok(self.start_battle(monsters, None, Aftermath::default(), Opening::Normal));
        }
        if !fitting.is_empty() && self.rng.chance_percent(chance) {
            let Some(mut monsters) = self.draw(&fitting).cloned() else {
                self.arrive();
                return Ok(None);
            };
            self.maybe_elite(&mut monsters);
            let opening = if self.rng.chance_percent(ENEMY_AMBUSH_PERCENT) {
                Opening::EnemyAmbush
            } else {
                Opening::Normal
            };
            return Ok(self.start_battle(monsters, None, Aftermath::default(), opening));
        }
        self.arrive();
        Ok(None)
    }

    /// A battle with one of the groups of the open trails touching the
    /// current node (only their own monsters: a boss fought here never comes
    /// back; the map's Elite may take one's place), with the party's ambush
    /// chance.
    fn ambush_here(&mut self) -> Result<Option<BattleOrder>, GameError> {
        self.require_map()?;
        let here = &self.save.position;
        let most = BASE_ENEMIES.max(self.save.party.len());
        let groups: Vec<EncounterGroup> = self
            .world
            .map
            .instances
            .get(&here.instance)
            .into_iter()
            .flat_map(|instance| &instance.trails)
            .filter(|t| (t.a == here.node || t.b == here.node) && t.chance > 0)
            .filter(|t| self.trail_open(t))
            .flat_map(|t| t.encounters.iter().cloned())
            .filter(|group| group.monsters.len() <= most && self.holds(&group.when))
            .collect();
        let Some(mut monsters) = self.draw(&groups).cloned() else {
            return Err(GameError::NoMonsters);
        };
        self.maybe_elite(&mut monsters);
        let opening = if self.rng.chance_percent(PARTY_AMBUSH_PERCENT) {
            Opening::PartyAmbush
        } else {
            Opening::Normal
        };
        Ok(self.start_battle(monsters, None, Aftermath::default(), opening))
    }

    /// Turns one of a drawn group into the place's Elite, now and then
    /// (`PLAN.md`, Categorias de monstro); never before the story lets the
    /// Campaign meet it.
    fn maybe_elite(&mut self, monsters: &mut Vec<MonsterId>) {
        let Some(elite) = self
            .world
            .map
            .instances
            .get(&self.save.position.instance)
            .and_then(|instance| instance.elite.clone())
        else {
            return;
        };
        let allowed = self.mode == GameMode::Multiplayer || self.holds(&elite.when);
        if allowed && !monsters.is_empty() && self.rng.chance_percent(ELITE_PERCENT) {
            self.put_in(monsters, elite.monster);
        }
    }

    /// `foe` in the place of one of `monsters`, drawn at random (alone when
    /// there are none).
    fn put_in(&mut self, monsters: &mut Vec<MonsterId>, foe: MonsterId) {
        if monsters.is_empty() {
            monsters.push(foe);
            return;
        }
        let len = u64::try_from(monsters.len()).unwrap_or(1);
        let at = usize::try_from(self.rng.below(len)).unwrap_or(0);
        monsters[at] = foe;
    }

    /// A rare foe of the node the party just reached, if one is up and its
    /// chance comes.
    fn rare_met_here(&mut self) -> Option<MonsterId> {
        let here = self.save.position.clone();
        let spawn = self
            .world
            .map
            .instances
            .get(&here.instance)?
            .rares
            .iter()
            .find(|rare| {
                rare.nodes.contains(&here.node) && !self.gone_rares.contains(&rare.monster)
            })
            .cloned()?;
        self.rng
            .chance_basis_points(spawn.chance.basis_points())
            .then_some(spawn.monster)
    }

    /// Notes every rare foe among `fallen` as gone, for the server.
    fn fell_rares(&mut self, fallen: &[MonsterId]) {
        for monster in fallen {
            if self.world.rare_spawn(monster).is_some() {
                self.gone_rares.insert(monster.clone());
                self.fallen_rares.push(monster.clone());
            }
        }
    }

    /// One of a trail's groups, by weight.
    fn draw<'a>(&mut self, groups: &'a [EncounterGroup]) -> Option<&'a Vec<MonsterId>> {
        let total: u64 = groups.iter().map(|g| u64::from(g.weight)).sum();
        if total == 0 {
            return None;
        }
        let mut roll = self.rng.below(total);
        groups
            .iter()
            .find(|g| {
                let weight = u64::from(g.weight);
                if roll < weight {
                    return true;
                }
                roll -= weight;
                false
            })
            .map(|g| &g.monsters)
    }

    fn interact(&mut self, ambush: bool) -> Result<Option<BattleOrder>, GameError> {
        self.require_map()?;
        let kind = self.here().ok_or(GameError::NoSuchNode)?.kind.clone();
        match kind {
            NodeKind::Path => Err(GameError::NothingHere),
            NodeKind::Exit { to } => {
                if self.mode == GameMode::Multiplayer && !self.progress.explored.contains(&to) {
                    return Err(GameError::Barrier);
                }
                self.save.position = to;
                self.explore();
                self.autosave();
                self.arrive();
                Ok(None)
            }
            NodeKind::Battle {
                monsters,
                flag,
                when,
                boss,
                music,
                on_win,
            } => {
                if self.progress.has(&flag) || !self.holds(&when) {
                    return Err(GameError::NothingHere);
                }
                let opening = if ambush && !boss && self.rng.chance_percent(PARTY_AMBUSH_PERCENT) {
                    Opening::PartyAmbush
                } else {
                    Opening::Normal
                };
                let after = Aftermath {
                    on_win,
                    ..Aftermath::default()
                };
                let fight = Fight {
                    monsters,
                    flag: Some(flag),
                    music,
                };
                Ok(self.start_fight(fight, after, opening, boss))
            }
            NodeKind::Chest {
                flag,
                items,
                equipment,
                kalds,
            } => self.open_chest(&flag, items, equipment, kalds),
            NodeKind::Npc { talks, .. } => {
                let talk = talks
                    .iter()
                    .find(|talk| self.holds(&talk.when))
                    .ok_or(GameError::NothingHere)?;
                self.scene = Scene::Dialogue {
                    dialogue: talk.dialogue.clone(),
                    line: 0,
                };
                Ok(None)
            }
            NodeKind::Shop { shop } => {
                self.scene = Scene::Shop { shop };
                Ok(None)
            }
            NodeKind::Trainer { classes } => {
                self.scene = Scene::Trainer { classes };
                Ok(None)
            }
            NodeKind::Temple => {
                for hero in &mut self.save.party {
                    hero.heal(&self.world);
                }
                self.save.temple = self.save.position.clone();
                self.autosave();
                self.scene = Scene::Rested;
                Ok(None)
            }
            NodeKind::Inn { price } => {
                let bill =
                    price.saturating_mul(u32::try_from(self.save.party.len()).unwrap_or(u32::MAX));
                if self.save.kalds < bill {
                    return Err(GameError::NotEnoughKalds);
                }
                self.save.kalds -= bill;
                for hero in &mut self.save.party {
                    hero.heal(&self.world);
                    hero.well_rested = Some(engine::WELL_RESTED_TICKS);
                }
                self.autosave();
                self.scene = Scene::Slept;
                Ok(None)
            }
            NodeKind::Sealed => Err(GameError::Sealed),
            NodeKind::Gather {
                quest,
                min,
                max,
                encounters,
            } => self.gather(quest, min..=max, &encounters),
        }
    }

    /// Enter where there is nothing else to do: Tauryen's thoughts here (the
    /// party's conversations play on their own, on arrival).
    fn look(&mut self) -> Result<(), GameError> {
        let node = self.here().ok_or(GameError::NoSuchNode)?.clone();
        let set = node
            .thoughts
            .iter()
            .find(|set| self.holds(&set.when))
            .ok_or(GameError::NothingHere)?;
        let here = &self.save.position;
        let lines = (1..=set.count)
            .map(|n| format!("thought-{}-{}-{}-{n}", here.instance, here.node, set.key))
            .collect();
        self.scene = Scene::Thought { lines, line: 0 };
        Ok(())
    }

    /// Takes a chest's loot, once (Campaign only).
    fn open_chest(
        &mut self,
        flag: &Flag,
        items: BTreeMap<ItemId, u16>,
        equipment: Vec<EquipmentId>,
        kalds: u32,
    ) -> Result<Option<BattleOrder>, GameError> {
        if self.mode != GameMode::Campaign || self.progress.has(flag) {
            return Err(GameError::NothingHere);
        }
        self.set_flag(flag);
        for (item, count) in &items {
            self.add_item(item, *count);
        }
        for piece in &equipment {
            self.add_equipment(piece);
        }
        self.save.kalds = self.save.kalds.saturating_add(kalds);
        self.scene = Scene::Found(Loot {
            items,
            equipment,
            kalds,
        });
        Ok(None)
    }

    // --- missions ------------------------------------------------------------

    /// A try at gathering for a mission under way: a fight drawn from the
    /// place's, whose win adds a yield drawn from `yields`.
    fn gather(
        &mut self,
        quest: QuestId,
        yields: std::ops::RangeInclusive<u16>,
        encounters: &[EncounterGroup],
    ) -> Result<Option<BattleOrder>, GameError> {
        if !self.save.quests.contains_key(&quest) {
            return Err(GameError::NothingHere);
        }
        let Some(mut monsters) = self.draw(encounters).cloned() else {
            return Err(GameError::NothingHere);
        };
        self.maybe_elite(&mut monsters);
        let span = u64::from(yields.end().saturating_sub(*yields.start())) + 1;
        let amount = yields.start() + u16::try_from(self.rng.below(span)).unwrap_or(0);
        let after = Aftermath {
            gathered: Some((quest, amount)),
            ..Aftermath::default()
        };
        Ok(self.start_battle(monsters, None, after, Opening::Normal))
    }

    /// Opens the Guild's board, drawing it for the player's rank: the
    /// first time, and after a promotion (the old missions go; their proofs
    /// stay in the bag).
    fn open_board(&mut self) -> Result<(), GameError> {
        self.require_map()?;
        let Some(NodeKind::Npc { board: true, .. }) = self.here().map(|node| &node.kind) else {
            return Err(GameError::NothingHere);
        };
        let rank = self.save.rank.ok_or(GameError::Unregistered)?;
        let mut board = self
            .save
            .board
            .take()
            .filter(|board| board.rank == rank)
            .unwrap_or(Board {
                rank,
                postings: Vec::new(),
                active: None,
            });
        while board.postings.len() < BOARD_SIZE {
            let posted: Vec<QuestId> = board.postings.iter().map(|p| p.quest.clone()).collect();
            let Some(posting) = self.draw_posting(rank, &posted) else {
                break;
            };
            board.postings.push(posting);
        }
        self.save.board = Some(board);
        self.scene = Scene::Board;
        Ok(())
    }

    /// A board mission of `rank` not among `posted`, its pay drawn.
    fn draw_posting(&mut self, rank: Rank, posted: &[QuestId]) -> Option<Posting> {
        let world = Arc::clone(&self.world);
        let pool: Vec<&QuestId> = world
            .map
            .quests
            .iter()
            .filter(|(id, def)| def.board && def.rank == rank && !posted.contains(id))
            .map(|(id, _)| id)
            .collect();
        let quest = (*self.pick(&pool)?).clone();
        let (kalds, equipment) = self.roll_reward(rank);
        Some(Posting {
            quest,
            kalds,
            equipment,
        })
    }

    /// One of `list`, drawn evenly; none from an empty list.
    fn pick<'a, T>(&mut self, list: &'a [T]) -> Option<&'a T> {
        let len = u64::try_from(list.len()).ok().filter(|len| *len > 0)?;
        list.get(usize::try_from(self.rng.below(len)).ok()?)
    }

    /// Kalds evenly between the two bounds.
    fn roll_kalds(&mut self, range: crate::def::KaldsRange) -> u32 {
        let crate::def::KaldsRange(low, high) = range;
        let spread = u64::from(high.saturating_sub(low)) + 1;
        low.saturating_add(u32::try_from(self.rng.below(spread)).unwrap_or(0))
    }

    /// What a mission of `rank` pays this time: kalds, and a piece from
    /// Silver on.
    fn roll_reward(&mut self, rank: Rank) -> (u32, Option<EquipmentId>) {
        let world = Arc::clone(&self.world);
        let Some(reward) = world.map.rewards.get(&rank) else {
            return (0, None);
        };
        let kalds = self.roll_kalds(reward.kalds);
        (kalds, self.pick(&reward.equipment).cloned())
    }

    fn accept_quest(&mut self, quest: &QuestId) -> Result<(), GameError> {
        if self.scene != Scene::Board {
            return Err(GameError::Busy);
        }
        let board = self.save.board.as_mut().ok_or(GameError::NotOnBoard)?;
        if !board.postings.iter().any(|p| &p.quest == quest) {
            return Err(GameError::NotOnBoard);
        }
        if board.active.as_ref() == Some(quest) {
            return Err(GameError::QuestTaken);
        }
        board.active = Some(quest.clone());
        Ok(())
    }

    /// Hands in the board mission under way; a new one is posted in its
    /// place.
    fn hand_in(&mut self) -> Result<(), GameError> {
        if self.scene != Scene::Board {
            return Err(GameError::Busy);
        }
        let world = Arc::clone(&self.world);
        let board = self.save.board.as_ref().ok_or(GameError::NothingHere)?;
        let quest = board.active.clone().ok_or(GameError::NothingHere)?;
        let index = board
            .postings
            .iter()
            .position(|p| p.quest == quest)
            .ok_or(GameError::NotOnBoard)?;
        let Some(QuestGoal::Collect { item, count }) =
            world.map.quests.get(&quest).map(|d| &d.goal)
        else {
            return Err(GameError::NotOnBoard);
        };
        let held = self.save.proofs.get(item).copied().unwrap_or(0);
        if held < *count {
            return Err(GameError::ProofsMissing);
        }
        if held == *count {
            self.save.proofs.remove(item);
        } else {
            self.save.proofs.insert(item.clone(), held - count);
        }
        let rank = board.rank;
        let others: Vec<QuestId> = board
            .postings
            .iter()
            .filter(|p| p.quest != quest)
            .map(|p| p.quest.clone())
            .collect();
        let next = self.draw_posting(rank, &others);
        let Some(board) = self.save.board.as_mut() else {
            return Err(GameError::NothingHere);
        };
        board.active = None;
        let paid = match (next, board.postings.get_mut(index)) {
            (Some(next), Some(slot)) => std::mem::replace(slot, next),
            _ => board.postings.remove(index),
        };
        self.save.kalds = self.save.kalds.saturating_add(paid.kalds);
        if let Some(piece) = &paid.equipment {
            self.add_equipment(piece);
        }
        self.scene = Scene::Paid {
            quest,
            loot: Loot {
                items: BTreeMap::new(),
                equipment: paid.equipment.into_iter().collect(),
                kalds: paid.kalds,
            },
        };
        Ok(())
    }

    /// Opens a sealed box: one piece from its list.
    fn open_box(&mut self, id: &BoxId) -> Result<(), GameError> {
        self.require_map()?;
        let world = Arc::clone(&self.world);
        let held = self.save.boxes.get(id).copied().unwrap_or(0);
        let def = world
            .map
            .boxes
            .get(id)
            .filter(|_| held > 0)
            .ok_or(GameError::NotOwned)?;
        let piece = self.pick(&def.pieces).cloned().ok_or(GameError::NotOwned)?;
        if held == 1 {
            self.save.boxes.remove(id);
        } else {
            self.save.boxes.insert(id.clone(), held - 1);
        }
        self.add_equipment(&piece);
        self.scene = Scene::Found(Loot {
            items: BTreeMap::new(),
            equipment: vec![piece],
            kalds: 0,
        });
        Ok(())
    }

    fn start_quest(&mut self, quest: &QuestId, progress: u16) {
        if !self.save.quests.contains_key(quest) && !self.save.quests_done.contains(quest) {
            self.save.quests.insert(quest.clone(), progress);
        }
    }

    /// Counts the monsters a won battle defeated toward the missions under
    /// way; queues the scenes reached and pays the missions completed.
    fn count_kills(&mut self, monsters: &[MonsterId], rewards: &mut Rewards) {
        let world = Arc::clone(&self.world);
        let active: Vec<QuestId> = self.save.quests.keys().cloned().collect();
        for quest in active {
            let Some(QuestGoal::Kill {
                monsters: kinds, ..
            }) = world.map.quests.get(&quest).map(|def| &def.goal)
            else {
                continue;
            };
            let killed = monsters.iter().filter(|m| kinds.contains(m)).count();
            self.advance_quest(&quest, u16::try_from(killed).unwrap_or(u16::MAX), rewards);
        }
    }

    /// Moves a mission under way forward by `by`: its scenes on the way are
    /// queued, and reaching its count completes it and pays it.
    fn advance_quest(&mut self, quest: &QuestId, by: u16, rewards: &mut Rewards) {
        let world = Arc::clone(&self.world);
        let (Some(def), Some(&before)) = (world.map.quests.get(quest), self.save.quests.get(quest))
        else {
            return;
        };
        let count = def.goal.count();
        let after = before.saturating_add(by).min(count);
        for event in &def.events {
            if before < event.at && event.at <= after {
                self.save.queued.push(event.dialogue.clone());
            }
        }
        if after >= count {
            self.save.quests.remove(quest);
            self.save.quests_done.insert(quest.clone());
            let (kalds, piece) = self.roll_reward(def.rank);
            self.save.kalds = self.save.kalds.saturating_add(kalds);
            rewards.kalds = rewards.kalds.saturating_add(kalds);
            if let Some(piece) = piece {
                self.add_equipment(&piece);
                rewards.equipment.push(piece);
            }
            for id in &def.boxes {
                let held = self.save.boxes.entry(id.clone()).or_insert(0);
                *held = held.saturating_add(1).min(MAX_STACK);
                rewards.boxes.push(id.clone());
            }
            rewards.quests_done.push(quest.clone());
        } else {
            self.save.quests.insert(quest.clone(), after);
        }
    }

    // --- dialogues and story ---------------------------------------------

    fn next(&mut self) -> Result<Option<BattleOrder>, GameError> {
        match std::mem::replace(&mut self.scene, Scene::Map) {
            Scene::Dialogue { dialogue, line } => {
                let def = self.world.map.dialogues.get(&dialogue);
                let lines = def.map_or(0, |def| def.lines.len());
                let has_choices = def.is_some_and(|def| !def.choices.is_empty());
                if line + 1 < lines {
                    self.scene = Scene::Dialogue {
                        dialogue,
                        line: line + 1,
                    };
                    return Ok(None);
                }
                if has_choices {
                    self.scene = Scene::Dialogue { dialogue, line };
                    return Err(GameError::Busy);
                }
                Ok(self.end_dialogue(&dialogue, &[]))
            }
            Scene::Victory { .. } => {
                if self.save.battle.is_some() {
                    self.scene = Scene::Battle;
                    return Ok(self.battle_order());
                }
                self.arrive();
                Ok(None)
            }
            Scene::Shop { .. } | Scene::Trainer { .. } | Scene::Board | Scene::Defeat => Ok(None),
            Scene::Paid { .. } => {
                self.scene = Scene::Board;
                Ok(None)
            }
            Scene::GameOver => Ok(self.load_checkpoint()),
            Scene::Rested | Scene::Slept | Scene::Found(_) => {
                self.arrive();
                Ok(None)
            }
            Scene::Thought { lines, line } if line + 1 < lines.len() => {
                self.scene = Scene::Thought {
                    lines,
                    line: line + 1,
                };
                Ok(None)
            }
            Scene::Notice(_) | Scene::Thought { .. } => {
                self.scene = Scene::Map;
                Ok(None)
            }
            scene @ (Scene::Map | Scene::Battle) => {
                self.scene = scene;
                Err(GameError::Busy)
            }
        }
    }

    fn choose(&mut self, index: u8) -> Result<Option<BattleOrder>, GameError> {
        let Scene::Dialogue { dialogue, line } = &self.scene else {
            return Err(GameError::Busy);
        };
        let def = self
            .world
            .map
            .dialogues
            .get(dialogue)
            .ok_or(GameError::NoSuchChoice)?;
        if *line + 1 < def.lines.len() {
            return Err(GameError::Busy);
        }
        let choice = def
            .choices
            .get(usize::from(index))
            .ok_or(GameError::NoSuchChoice)?
            .effects
            .clone();
        let dialogue = dialogue.clone();
        self.scene = Scene::Map;
        Ok(self.end_dialogue(&dialogue, &choice))
    }

    fn end_dialogue(
        &mut self,
        dialogue: &DialogueId,
        choice: &[StoryEffect],
    ) -> Option<BattleOrder> {
        let mut effects = choice.to_vec();
        if let Some(def) = self.world.map.dialogues.get(dialogue) {
            effects.extend(def.effects.iter().cloned());
        }
        let order = self.apply(&effects);
        // A scene the story queued, or the arrival scene of where it sent
        // the party, plays next.
        if order.is_none() && self.scene == Scene::Map {
            self.arrive();
        }
        order
    }

    /// Runs story effects in order. A battle effect is always last (checked
    /// with the content) and starts the battle. Before a boss, the Campaign
    /// saves ahead of every effect, so a Game Over replays the whole scene.
    fn apply(&mut self, effects: &[StoryEffect]) -> Option<BattleOrder> {
        // A boss that ambushes on arrival was saved for before the walk in.
        if has_boss(effects) && !self.boss_ambush_at(&self.save.position) {
            self.autosave();
        }
        for effect in effects {
            match effect {
                StoryEffect::SetFlag { flag } => self.set_flag(flag),
                StoryEffect::Join {
                    hero,
                    level,
                    guest,
                    skills,
                } => self.join(hero, *level, *guest, skills.as_deref()),
                StoryEffect::Leave { hero } => self.leave(hero),
                StoryEffect::Objective { message } => self.save.objective.clone_from(message),
                StoryEffect::SetRank { rank } => self.save.rank = Some(*rank),
                StoryEffect::StartQuest { quest, progress } => self.start_quest(quest, *progress),
                StoryEffect::Sky { sky } => self.save.sky = *sky,
                StoryEffect::Give { item, count } => self.add_item(item, *count),
                StoryEffect::GiveEquipment { id } => self.add_equipment(id),
                StoryEffect::Kalds { amount } => {
                    self.save.kalds = self.save.kalds.saturating_add(*amount);
                }
                StoryEffect::Heal => {
                    for hero in &mut self.save.party {
                        hero.heal(&self.world);
                    }
                }
                StoryEffect::Battle {
                    monsters,
                    music,
                    on_win,
                    on_escape,
                    ..
                } => {
                    let after = Aftermath {
                        on_win: on_win.clone(),
                        on_escape: on_escape.clone(),
                        gathered: None,
                    };
                    let fight = Fight {
                        monsters: monsters.clone(),
                        flag: None,
                        music: music.clone(),
                    };
                    return self.start_fight(fight, after, Opening::Normal, false);
                }
                StoryEffect::Autosave => self.autosave(),
                StoryEffect::TakeQuestItem { item } => {
                    self.save.quest_items.remove(item);
                }
                StoryEffect::Travel { to } => {
                    self.save.position = to.clone();
                    self.explore();
                }
                StoryEffect::Scene { dialogue } => self.save.queued.push(dialogue.clone()),
            }
        }
        None
    }

    /// Brings `hero` into the party. A guest takes the skills this scene
    /// names (or its own default), each at level 1, for this stay only.
    fn join(
        &mut self,
        hero: &crate::HeroId,
        level: Option<u8>,
        guest: bool,
        skills: Option<&[engine::ActionId]>,
    ) {
        if self.save.party.len() >= MAX_PARTY || self.save.party.iter().any(|h| &h.hero == hero) {
            return;
        }
        let mut joined = self.save.benched.remove(hero).unwrap_or_else(|| {
            let level = level.unwrap_or_else(|| {
                let levels: u32 = self.save.party.iter().map(|h| u32::from(h.level)).sum();
                let count = u32::try_from(self.save.party.len()).unwrap_or(1).max(1);
                u8::try_from((levels + count / 2) / count).unwrap_or(1)
            });
            HeroState::new(&self.world, hero, level.max(1))
        });
        joined.guest = guest;
        joined.guest_skills = if guest {
            skills.map_or_else(
                || {
                    self.world
                        .map
                        .heroes
                        .get(hero)
                        .map_or_else(Vec::new, |def| def.guest_skills.clone())
                },
                <[engine::ActionId]>::to_vec,
            )
        } else {
            Vec::new()
        };
        self.save.party.push(joined);
    }

    fn leave(&mut self, hero: &crate::HeroId) {
        if let Some(index) = self.save.party.iter().position(|h| &h.hero == hero) {
            let left = self.save.party.remove(index);
            self.save.benched.insert(left.hero.clone(), left);
        }
    }

    fn add_item(&mut self, item: &ItemId, count: u16) {
        let held = self.save.inventory.entry(item.clone()).or_insert(0);
        *held = held.saturating_add(count).min(MAX_STACK);
    }

    fn add_equipment(&mut self, id: &EquipmentId) {
        let held = self.save.bag.entry(id.clone()).or_insert(0);
        *held = held.saturating_add(1).min(MAX_STACK);
    }

    // --- battles -----------------------------------------------------------

    /// Owes the player a battle (saved, so it survives a dropped
    /// connection) without starting it yet.
    fn owe_battle(&mut self, fight: Fight, after: Aftermath, opening: Opening) {
        let Fight {
            monsters,
            flag,
            music,
        } = fight;
        self.progress
            .known
            .monsters
            .extend(monsters.iter().cloned());
        self.save.battle = Some(SavedBattle {
            monsters,
            flag,
            music,
            on_win: after.on_win,
            on_escape: after.on_escape,
            gathered: after.gathered,
            opening,
            seed: self.rng.next_u64(),
            record: BattleRecord::default(),
        });
    }

    fn start_battle(
        &mut self,
        monsters: Vec<MonsterId>,
        flag: Option<Flag>,
        after: Aftermath,
        opening: Opening,
    ) -> Option<BattleOrder> {
        let fight = Fight {
            monsters,
            flag,
            music: None,
        };
        self.start_fight(fight, after, opening, false)
    }

    /// Starts a battle; before a boss, the Campaign saves first, so a Game
    /// Over comes back to the moment before it (free to prepare).
    fn start_fight(
        &mut self,
        fight: Fight,
        after: Aftermath,
        opening: Opening,
        boss: bool,
    ) -> Option<BattleOrder> {
        if boss {
            self.autosave();
        }
        self.owe_battle(fight, after, opening);
        self.scene = Scene::Battle;
        self.battle_order()
    }

    /// The party ran while an escape was on offer: no rewards; it keeps its
    /// wounds and what is left of its rest (a knocked-out hero gets up
    /// with 1 HP), then the battle's
    /// escape effects play.
    fn escaped(&mut self, battle: &SavedBattle, party: &[HeroAfter]) {
        for (hero, after) in self.save.party.iter_mut().zip(party) {
            hero.hp = after.hp.max(1);
            hero.mp = after.mp;
            hero.well_rested = after.well_rested;
        }
        self.scene = Scene::Map;
        self.apply(&battle.on_escape);
        if self.scene == Scene::Map {
            self.arrive();
        }
    }

    /// The Campaign ends in a Game Over; the Multiplayer brings the party
    /// back at its Temple.
    fn defeat(&mut self) {
        if self.mode == GameMode::Campaign {
            self.scene = Scene::GameOver;
            return;
        }
        for hero in &mut self.save.party {
            hero.heal(&self.world);
        }
        self.save.position = self.save.temple.clone();
        self.scene = Scene::Defeat;
    }

    /// The scene arriving at `node` plays now: its first event whose
    /// condition holds.
    fn arrival_event<'a>(&self, node: &'a NodeDef) -> Option<&'a crate::def::EventDef> {
        node.events.iter().find(|event| self.holds(&event.when))
    }

    /// Whether arriving at `position` plays a scene that starts a boss
    /// battle (an ambush).
    fn boss_ambush_at(&self, position: &Position) -> bool {
        self.node_at(position)
            .and_then(|node| self.arrival_event(node))
            .and_then(|event| self.world.map.dialogues.get(&event.dialogue))
            .is_some_and(|dialogue| has_boss(&dialogue.effects))
    }

    /// Campaign only: remembers this moment for a Game Over.
    fn autosave(&mut self) {
        if self.mode != GameMode::Campaign {
            return;
        }
        let mut save = self.save();
        save.checkpoint = None;
        self.save.checkpoint = Some(Box::new(Checkpoint {
            save,
            progress: self.progress.clone(),
        }));
    }

    /// After a Game Over: back to the last auto save, the story as it was. A
    /// follow-up boss saved with its battle resumes in it. The encounter luck
    /// goes on rather than replaying, so the same ambush does not wait
    /// right after every Game Over.
    fn load_checkpoint(&mut self) -> Option<BattleOrder> {
        let checkpoint = self.save.checkpoint.take()?;
        self.save = checkpoint.save.clone();
        // What the player came to know stays known (the boss that won).
        let known = std::mem::take(&mut self.progress.known);
        self.progress = checkpoint.progress.clone();
        self.progress.known = known;
        self.save.checkpoint = Some(checkpoint);
        self.come_back_from_lost_places();
        self.explore();
        if self.save.battle.is_some() {
            self.scene = Scene::Battle;
            return self.battle_order();
        }
        self.scene = Scene::Map;
        self.arrive();
        None
    }

    /// What `monster` leaves: each drop rolls on its own, all of them may
    /// come at once; a Unique piece only once per account, and never while
    /// the party holds one.
    fn roll_drops(
        &mut self,
        world: &World,
        monster: &crate::def::MonsterDef,
        rewards: &mut Rewards,
    ) {
        // Each drop rolls on its own: all of them may come at once.
        for drop in &monster.drops {
            if !self.rng.chance_basis_points(drop.chance.basis_points()) {
                continue;
            }
            let unique = world.items.get(&drop.item).map(|i| i.rarity) == Some(Rarity::Unique);
            if unique {
                let held = self.save.inventory.get(&drop.item).is_some_and(|&n| n > 0)
                    || rewards.items.contains_key(&drop.item);
                if held || !self.progress.uniques.items.insert(drop.item.clone()) {
                    continue;
                }
            }
            let count = self.roll_count(drop.count);
            *rewards.items.entry(drop.item.clone()).or_insert(0) += count;
        }
        for drop in &monster.equipment_drops {
            if !self.rng.chance_basis_points(drop.chance.basis_points()) {
                continue;
            }
            let unique =
                world.map.equipment.get(&drop.id).map(|e| e.rarity) == Some(Rarity::Unique);
            if unique {
                let held = self.holds_piece(&drop.id) || rewards.equipment.contains(&drop.id);
                if held || !self.progress.uniques.equipment.insert(drop.id.clone()) {
                    continue;
                }
            }
            for _ in 0..self.roll_count(drop.count) {
                rewards.equipment.push(drop.id.clone());
            }
        }
        for drop in &monster.loot {
            if self.rng.chance_basis_points(drop.chance.basis_points()) {
                let count = self.roll_count(drop.count);
                *rewards.loot.entry(drop.id.clone()).or_insert(0) += count;
            }
        }
        // What the party's gear carves from a foe of its race.
        if let Some(race) = monster.battle.race {
            let bounties: Vec<(ItemId, crate::def::Chance)> = self
                .save
                .party
                .iter()
                .flat_map(|hero| world.gear_bonuses(hero))
                .flat_map(|bonus| &bonus.bounties)
                .filter(|bounty| bounty.race == race)
                .map(|bounty| (bounty.item.clone(), bounty.chance))
                .collect();
            for (item, chance) in bounties {
                if self.rng.chance_basis_points(chance.basis_points()) {
                    *rewards.items.entry(item).or_insert(0) += 1;
                }
            }
        }
        if let Some(proof) = &monster.quest_drop {
            let so_far = rewards
                .collected
                .iter()
                .find(|(item, _)| item == proof)
                .map_or(0, |(_, count)| *count);
            if self.collecting(world, proof).is_some() || so_far < self.proofs_wanted(world, proof)
            {
                match rewards.collected.iter_mut().find(|(item, _)| item == proof) {
                    Some((_, count)) => *count += 1,
                    None => rewards.collected.push((proof.clone(), 1)),
                }
            }
        }
    }

    /// Proofs the fallen left go to the story's mission that collects
    /// them, or to the bag for the board's.
    fn credit_proofs(&mut self, world: &World, rewards: &mut Rewards) {
        for (item, count) in rewards.collected.clone() {
            if let Some(quest) = self.collecting(world, &item) {
                self.advance_quest(&quest, count, rewards);
            } else {
                let held = self.save.proofs.entry(item).or_insert(0);
                *held = held.saturating_add(count).min(MAX_STACK);
            }
        }
    }

    /// How many more of `item` the board mission under way asks for
    /// than the bag holds.
    fn proofs_wanted(&self, world: &World, item: &QuestItemId) -> u16 {
        let Some(quest) = self.save.board.as_ref().and_then(|b| b.active.as_ref()) else {
            return 0;
        };
        match world.map.quests.get(quest).map(|def| &def.goal) {
            Some(QuestGoal::Collect {
                item: wanted,
                count,
            }) if wanted == item => {
                count.saturating_sub(self.save.proofs.get(item).copied().unwrap_or(0))
            }
            _ => 0,
        }
    }

    /// The story's mission under way that collects `item`, if any.
    fn collecting(&self, world: &World, item: &QuestItemId) -> Option<QuestId> {
        self.save.quests.keys().find_map(|quest| {
            let def = world.map.quests.get(quest)?;
            matches!(&def.goal, QuestGoal::Collect { item: wanted, .. } if wanted == item)
                .then(|| quest.clone())
        })
    }

    /// How many of a drop come: evenly between its two bounds.
    fn roll_count(&mut self, count: crate::def::DropCount) -> u16 {
        let crate::def::DropCount(min, max) = count;
        let spread = u64::from(max.saturating_sub(min)) + 1;
        min + u16::try_from(self.rng.below(spread)).unwrap_or(0)
    }

    /// Whether the party has `piece`, in the bag or worn.
    fn holds_piece(&self, piece: &EquipmentId) -> bool {
        self.save.bag.get(piece).is_some_and(|&n| n > 0)
            || self
                .save
                .party
                .iter()
                .any(|hero| hero.gear.values().any(|worn| worn == piece))
    }

    /// Pays for the monsters the battle began with: one called in (a
    /// summon, a raised body) leaves no experience and no loot.
    fn victory(&mut self, battle: SavedBattle, party: &[HeroAfter]) {
        let mut rewards = Rewards::default();
        let world = Arc::clone(&self.world);
        for monster in battle
            .monsters
            .iter()
            .filter_map(|m| world.map.monsters.get(m))
        {
            rewards.xp = rewards.xp.saturating_add(monster.xp);
            let dropped = self.roll_kalds(monster.kalds);
            rewards.kalds = rewards.kalds.saturating_add(dropped);
            self.roll_drops(&world, monster, &mut rewards);
            rewards
                .quest_items
                .extend(monster.quest_items.iter().cloned());
        }
        self.save
            .quest_items
            .extend(rewards.quest_items.iter().cloned());
        for (item, count) in &rewards.items {
            self.add_item(item, *count);
        }
        for piece in &rewards.equipment {
            self.add_equipment(piece);
        }
        for (loot, count) in &rewards.loot {
            let held = self.save.loot.entry(loot.clone()).or_insert(0);
            *held = held.saturating_add(*count).min(MAX_STACK);
        }
        self.save.kalds = self.save.kalds.saturating_add(rewards.kalds);
        self.count_kills(&battle.monsters, &mut rewards);
        self.fell_rares(&battle.monsters);
        self.credit_proofs(&world, &mut rewards);
        if let Some((quest, amount)) = &battle.gathered {
            rewards.gathered.push((quest.clone(), *amount));
            self.advance_quest(quest, *amount, &mut rewards);
        }

        let world = Arc::clone(&self.world);
        for (
            hero,
            &HeroAfter {
                hp,
                mp,
                well_rested,
            },
        ) in self.save.party.iter_mut().zip(party)
        {
            hero.mp = mp;
            hero.well_rested = well_rested;
            if hp == 0 {
                hero.hp = 1;
                continue;
            }
            hero.hp = hp;
            if hero.guest {
                continue;
            }
            let mastery_before = hero.mastery.level;
            let level = (hero.gain_xp(&world, rewards.xp) > 0).then_some(hero.level);
            let mastery = (hero.mastery.level > mastery_before).then_some(hero.mastery.level);
            if level.is_some() || mastery.is_some() {
                rewards.level_ups.push(LevelUp {
                    hero: hero.hero.clone(),
                    level,
                    mastery,
                });
            }
        }
        if let Some(flag) = &battle.flag {
            self.set_flag(flag);
        }
        // Applied now, so a dropped connection cannot lose them; only a
        // follow-up battle waits for the player to close the rewards.
        let mut effects = battle.on_win;
        let follow_up = effects.pop_if(|effect| matches!(effect, StoryEffect::Battle { .. }));
        self.apply(&effects);
        if let Some(StoryEffect::Battle {
            monsters,
            boss,
            music,
            on_win,
            on_escape,
        }) = follow_up
        {
            self.owe_battle(
                Fight {
                    monsters,
                    flag: None,
                    music,
                },
                Aftermath {
                    on_win,
                    on_escape,
                    gathered: None,
                },
                Opening::Normal,
            );
            if boss {
                self.autosave();
            }
        }
        self.scene = Scene::Victory { rewards };
    }

    // --- shop, equipment, items -------------------------------------------

    fn price(&self, good: &ShopGood) -> Result<u32, GameError> {
        let Scene::Shop { shop } = &self.scene else {
            return Err(GameError::Busy);
        };
        self.world
            .map
            .shops
            .get(shop)
            .filter(|def| sells(def, good))
            .and_then(|_| self.world.listed_price(good))
            .ok_or(GameError::NotForSale)
    }

    fn held(&self, good: &ShopGood) -> u16 {
        match good {
            ShopGood::Item { id } => self.save.inventory.get(id).copied().unwrap_or(0),
            ShopGood::Equipment { id } => self.save.bag.get(id).copied().unwrap_or(0),
            ShopGood::Loot { id } => self.save.loot.get(id).copied().unwrap_or(0),
            ShopGood::Tool { id } => u16::from(self.save.tools.contains(id)),
        }
    }

    fn buy(&mut self, good: &ShopGood, count: u16) -> Result<(), GameError> {
        let total = self.price(good)?.saturating_mul(u32::from(count));
        if count == 0 {
            return Err(GameError::NotForSale);
        }
        if total > self.save.kalds {
            return Err(GameError::NotEnoughKalds);
        }
        let most = if matches!(good, ShopGood::Tool { .. }) {
            1
        } else {
            MAX_STACK
        };
        if self.held(good).saturating_add(count) > most {
            return Err(GameError::BagFull);
        }
        self.save.kalds -= total;
        match good {
            ShopGood::Item { id } => self.add_item(id, count),
            ShopGood::Equipment { id } => {
                for _ in 0..count {
                    self.add_equipment(id);
                }
            }
            ShopGood::Tool { id } => {
                self.save.tools.insert(id.clone());
            }
            // No shop lists loot: `price` refused it above.
            ShopGood::Loot { .. } => {}
        }
        Ok(())
    }

    /// Sells `count` of `good` to the shop on screen: any shop buys any
    /// item, piece or loot.
    fn sell(&mut self, good: &ShopGood, count: u16) -> Result<(), GameError> {
        if !matches!(self.scene, Scene::Shop { .. }) {
            return Err(GameError::Busy);
        }
        let price = self.world.sale_price(good).ok_or(GameError::NotForSale)?;
        if count == 0 || self.held(good) < count {
            return Err(GameError::NotOwned);
        }
        match good {
            ShopGood::Item { id } => take(&mut self.save.inventory, id, count),
            ShopGood::Equipment { id } => take(&mut self.save.bag, id, count),
            ShopGood::Loot { id } => take(&mut self.save.loot, id, count),
            ShopGood::Tool { .. } => {}
        }
        self.save.kalds = self
            .save
            .kalds
            .saturating_add(price.saturating_mul(u32::from(count)));
        Ok(())
    }

    /// Wears `id` in `slot` (or takes off what is there): its kind must
    /// suit the hero's class, its level the hero's. A two-handed weapon
    /// leaves the left hand empty; a shield cannot go beside one. A dagger
    /// may go in the left hand beside another (half its Attack counts), and
    /// comes off when the right hand takes anything but a dagger.
    fn equip(&mut self, hero: u8, slot: Slot, id: Option<EquipmentId>) -> Result<(), GameError> {
        if !matches!(self.scene, Scene::Map | Scene::Shop { .. }) {
            return Err(GameError::Busy);
        }
        let index = usize::from(hero);
        let world = Arc::clone(&self.world);
        let state = self.save.party.get(index).ok_or(GameError::NoSuchHero)?;
        if state.guest {
            return Err(GameError::Guest);
        }
        let class = world
            .map
            .heroes
            .get(&state.hero)
            .and_then(|def| world.map.classes.get(&def.class))
            .ok_or(GameError::NoSuchHero)?;
        let kind = |piece: Option<&EquipmentId>| {
            piece
                .and_then(|id| world.map.equipment.get(id))
                .and_then(|def| def.weapon)
        };
        let two_handed =
            |piece: Option<&EquipmentId>| kind(piece).is_some_and(engine::WeaponKind::two_handed);
        let dagger = |piece: Option<&EquipmentId>| kind(piece) == Some(engine::WeaponKind::Dagger);
        let mut freed = None;
        // Taking a dagger off the right hand, or putting anything else there,
        // leaves no dagger to pair the left one with.
        if slot == Slot::RightHand
            && dagger(state.gear.get(&Slot::LeftHand))
            && !dagger(id.as_ref())
        {
            freed = Some(Slot::LeftHand);
        }
        if let Some(id) = &id {
            let def = world.map.equipment.get(id).ok_or(GameError::CannotEquip)?;
            let off_hand = slot == Slot::LeftHand
                && dagger(Some(id))
                && dagger(state.gear.get(&Slot::RightHand));
            if (def.slot != slot && !off_hand) || !class.gear.fits(def) {
                return Err(GameError::CannotEquip);
            }
            if state.level < def.level {
                return Err(GameError::LevelTooLow);
            }
            if slot == Slot::LeftHand && two_handed(state.gear.get(&Slot::RightHand)) {
                return Err(GameError::HandsFull);
            }
            if self.save.bag.get(id).copied().unwrap_or(0) == 0 {
                return Err(GameError::NotOwned);
            }
            if slot == Slot::RightHand && two_handed(Some(id)) {
                freed = Some(Slot::LeftHand);
            }
            let held = self.save.bag.entry(id.clone()).or_insert(0);
            *held -= 1;
            self.save.bag.retain(|_, held| *held > 0);
        }
        let gear = &mut self.save.party[index].gear;
        let mut off: Vec<EquipmentId> = freed.and_then(|s| gear.remove(&s)).into_iter().collect();
        let old = match id {
            Some(id) => gear.insert(slot, id),
            None => gear.remove(&slot),
        };
        off.extend(old);
        for piece in &off {
            self.add_equipment(piece);
        }
        let state = &mut self.save.party[index];
        world.fit_pools(state);
        Ok(())
    }

    fn use_item(&mut self, item: &ItemId, hero: u8) -> Result<(), GameError> {
        self.require_map()?;
        if self.save.inventory.get(item).copied().unwrap_or(0) == 0 {
            return Err(GameError::NotOwned);
        }
        let action = self
            .world
            .items
            .get(item)
            .and_then(|def| self.world.actions.get(&def.action))
            .ok_or(GameError::NotUsableHere)?;
        // A tonic's second effect (MP after HP) works here too.
        let effects: Vec<Effect> = std::iter::once(action.effect.clone())
            .chain(action.also.as_deref().cloned())
            .collect();
        let world = Arc::clone(&self.world);
        let state = self
            .save
            .party
            .get_mut(usize::from(hero))
            .ok_or(GameError::NoSuchHero)?;
        let full = world.hero_stats(state).ok_or(GameError::NoSuchHero)?;
        // The same roll and Vitality (Spirit) bonus as in battle.
        let mut roll = |amount: u16, up_to: Option<u16>| {
            let (least, most) = engine::restore_range(amount, up_to);
            u64::from(least) + self.rng.below(u64::from(most - least) + 1)
        };
        let mut used = false;
        for effect in effects {
            match effect {
                Effect::RestoreHp { amount, up_to } if state.hp < full.max_hp => {
                    let restored = engine::from_item(roll(amount, up_to), full.attributes.vitality);
                    state.hp = state
                        .hp
                        .saturating_add(u32::try_from(restored).unwrap_or(u32::MAX))
                        .min(full.max_hp);
                    used = true;
                }
                Effect::RestoreMp { amount, up_to } if state.mp < full.max_mp => {
                    let restored = engine::from_item(roll(amount, up_to), full.attributes.spirit);
                    state.mp = state
                        .mp
                        .saturating_add(u16::try_from(restored).unwrap_or(u16::MAX))
                        .min(full.max_mp);
                    used = true;
                }
                _ => {}
            }
        }
        if !used {
            return Err(GameError::NotUsableHere);
        }
        if let Some(held) = self.save.inventory.get_mut(item) {
            *held -= 1;
        }
        self.save.inventory.retain(|_, held| *held > 0);
        Ok(())
    }
}

/// Whether the effects start a boss battle.
fn has_boss(effects: &[StoryEffect]) -> bool {
    effects
        .iter()
        .any(|effect| matches!(effect, StoryEffect::Battle { boss: true, .. }))
}

/// Whether `shop` sells `good` (loot is never sold to the party).
pub(crate) fn sells(shop: &crate::def::ShopDef, good: &ShopGood) -> bool {
    match good {
        ShopGood::Item { id } => shop.items.contains(id),
        ShopGood::Equipment { id } => shop.equipment.contains(id),
        ShopGood::Tool { id } => shop.tools.contains(id),
        ShopGood::Loot { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use engine::{Battle, PartyControl};

    use super::*;
    use crate::def::Rank;
    use crate::test_world::{position, world};
    use crate::view::{Fog, NodeKindView, SceneView};

    /// The test world with an Elite slime in the field (met once `flag` is
    /// set) and a Miniboss slime at the road, met on every arrival.
    fn game_with_rares(mode: GameMode) -> Game {
        let mut world = (*world()).clone();
        let slime = world.map.monsters[&MonsterId::new("slime")].clone();
        for (id, rank) in [
            ("elite-slime", engine::MonsterRank::Elite),
            ("king-slime", engine::MonsterRank::Miniboss),
        ] {
            let mut def = slime.clone();
            def.battle.name = format!("monster-{id}");
            def.battle.rank = rank;
            world.map.monsters.insert(MonsterId::new(id), def);
        }
        let Some(field) = world
            .map
            .instances
            .get_mut(&crate::InstanceId::new("field"))
        else {
            panic!("the test world has a field");
        };
        field.elite = Some(crate::def::EliteDef {
            monster: MonsterId::new("elite-slime"),
            when: Condition {
                requires: vec![Flag::new("report-done")],
                ..Condition::default()
            },
        });
        field.rares = vec![crate::def::RareSpawn {
            monster: MonsterId::new("king-slime"),
            nodes: vec![NodeId::new("road")],
            chance: crate::def::Chance::try_from("100%".to_owned()).unwrap(),
            respawn_hours: [2, 3],
        }];
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        Game::new(world, mode, Progress::default(), save)
    }

    fn elites_in(game: &mut Game, draws: usize) -> Vec<usize> {
        (0..draws)
            .map(|_| {
                let mut group = vec![MonsterId::new("slime"); 3];
                game.maybe_elite(&mut group);
                group.iter().filter(|m| m.as_str() == "elite-slime").count()
            })
            .collect()
    }

    #[test]
    fn an_elite_takes_the_place_of_one_of_a_group_now_and_then() {
        let mut game = game_with_rares(GameMode::Multiplayer);
        let elites = elites_in(&mut game, 4_000);
        assert!(elites.iter().all(|&n| n <= 1));
        let met = elites.iter().sum::<usize>();
        assert!((120..=280).contains(&met), "{met} elites in 4000 fights");
    }

    #[test]
    fn the_campaign_meets_an_elite_only_once_the_story_allows() {
        let mut game = game_with_rares(GameMode::Campaign);
        assert_eq!(elites_in(&mut game, 1_000).iter().sum::<usize>(), 0);
        game.progress.flags.insert(Flag::new("report-done"));
        assert!(elites_in(&mut game, 1_000).iter().sum::<usize>() > 0);
    }

    #[test]
    fn a_rare_foe_is_met_at_its_spot_while_it_is_up_and_its_fall_goes_to_the_server() {
        let mut game = game_with_rares(GameMode::Campaign);
        let Some(order) = walk(&mut game, "road") else {
            panic!("the king slime waits at the road");
        };
        assert!(
            order
                .setup
                .encounter
                .enemies
                .iter()
                .any(|enemy| enemy.name == "monster-king-slime")
        );
        win(&mut game);
        assert_eq!(game.take_fallen_rares(), vec![MonsterId::new("king-slime")]);
        assert_eq!(game.take_fallen_rares(), Vec::<MonsterId>::new());

        game.set_gone_rares(BTreeSet::from([MonsterId::new("king-slime")]));
        // The trail back fights too: win it to walk on.
        if walk(&mut game, "home").is_some() {
            win(&mut game);
        }
        let again = walk(&mut game, "road");
        assert!(again.is_none_or(|order| {
            order
                .setup
                .encounter
                .enemies
                .iter()
                .all(|enemy| enemy.name != "monster-king-slime")
        }));
    }

    fn new_game() -> Game {
        let world = world();
        let save = Save::new(&world, 1);
        Game::new(world, GameMode::Campaign, Progress::default(), save)
    }

    fn walk(game: &mut Game, node: &str) -> Option<BattleOrder> {
        game.act(GameCommand::Move {
            node: NodeId::new(node),
        })
        .unwrap()
    }

    /// Plays the battle to its end with the engine on both sides.
    fn fight(game: &mut Game, order: BattleOrder) -> Outcome {
        let mut battle = Battle::new(order.setup, order.seed, PartyControl::Ai).unwrap();
        while battle.outcome().is_none() {
            battle.step();
        }
        let party: Vec<_> = battle
            .combatants()
            .iter()
            .filter(|c| c.side() == engine::Side::Party)
            .map(HeroAfter::of)
            .collect();
        let outcome = battle.outcome().unwrap();
        game.finish_battle(outcome, &party, battle.inventory(), &[]);
        outcome
    }

    /// How many slimes a road battle brought (1 to 3).
    fn slimes_met(order: &BattleOrder) -> u32 {
        u32::try_from(order.setup.encounter.enemies.len()).unwrap()
    }

    fn finish(game: &mut Game, outcome: Outcome, party: &[(u32, u16)]) {
        let inventory = game.save.inventory.clone();
        game.finish_battle(outcome, &after(party), &inventory, &[]);
    }

    /// Party members leaving a battle with these HP and MP, not rested.
    fn after(party: &[(u32, u16)]) -> Vec<HeroAfter> {
        party
            .iter()
            .map(|&(hp, mp)| HeroAfter {
                hp,
                mp,
                well_rested: None,
            })
            .collect()
    }

    #[test]
    fn walking_a_trail_explores_and_may_meet_monsters() {
        let mut game = new_game();

        let order = walk(&mut game, "road").expect("a 100% trail always meets monsters");

        assert_eq!(game.save.position, position("field", "road"));
        assert!(game.progress.explored.contains(&position("field", "road")));
        assert_eq!(order.setup.encounter.enemies[0].name, "monster-slime");
        assert!(game.in_battle());
        assert_eq!(
            game.act(GameCommand::Move {
                node: NodeId::new("home")
            }),
            Err(GameError::Busy)
        );
    }

    /// Wins the ordered battle at once and closes the rewards.
    fn win(game: &mut Game) {
        let party: Vec<_> = game.save.party.iter().map(|h| (h.hp, h.mp)).collect();
        finish(game, Outcome::Victory, &party);
        while game.scene != Scene::Map {
            game.act(GameCommand::Next).unwrap();
        }
    }

    #[test]
    fn walking_into_monsters_is_sometimes_an_enemy_ambush() {
        let mut game = new_game();
        let mut openings = Vec::new();
        for step in 0..200 {
            let to = if step % 2 == 0 { "road" } else { "home" };
            let order = walk(&mut game, to).expect("a 100% trail always meets monsters");
            openings.push(order.setup.encounter.opening);
            win(&mut game);
        }

        assert!(openings.contains(&Opening::EnemyAmbush));
        assert!(!openings.contains(&Opening::PartyAmbush));
    }

    #[test]
    fn ambush_finds_the_trail_monsters_and_never_gets_ambushed() {
        let mut game = new_game();
        let mut openings = Vec::new();
        for _ in 0..60 {
            let order = game.act(GameCommand::Ambush).unwrap().expect("a battle");
            assert_eq!(order.setup.encounter.enemies[0].name, "monster-slime");
            openings.push(order.setup.encounter.opening);
            win(&mut game);
        }

        assert_eq!(game.save.position, position("field", "home"), "no walking");
        assert!(openings.contains(&Opening::PartyAmbush));
        assert!(!openings.contains(&Opening::EnemyAmbush));
    }

    #[test]
    fn ambush_needs_monsters_on_a_trail_around() {
        let mut game = new_game();
        game.save.position = position("field", "gate");

        assert_eq!(game.act(GameCommand::Ambush), Err(GameError::NoMonsters));
    }

    #[test]
    fn only_open_trails_to_existing_nodes_can_be_walked() {
        let mut game = new_game();
        let order = walk(&mut game, "road").unwrap();
        fight(&mut game, order);
        game.act(GameCommand::Next).unwrap();

        let refused = |game: &mut Game, node: &str| {
            game.act(GameCommand::Move {
                node: NodeId::new(node),
            })
        };
        assert_eq!(refused(&mut game, "nowhere"), Err(GameError::NoSuchNode));
        assert_eq!(refused(&mut game, "road"), Err(GameError::NoTrail));
        assert_eq!(refused(&mut game, "den"), Ok(None));
        assert_eq!(
            game.scene,
            Scene::Notice("tool-rope.needed".to_owned()),
            "a closed way tells why"
        );
        assert_eq!(game.save.position, position("field", "road"));
    }

    #[test]
    fn a_victory_pays_experience_money_and_drops() {
        let mut game = new_game();
        let slimes = slimes_met(&walk(&mut game, "road").unwrap());

        finish(&mut game, Outcome::Victory, &[(40, 3)]);

        let hero = &game.save.party[0];
        let (level, xp) = crate::progression::add_xp(1, 0, 25 * slimes);
        assert_eq!((hero.level, hero.xp), (level, xp));
        let max_at = |level| {
            let state = HeroState::new(&game.world, &hero.hero, level);
            game.world.hero_stats(&state).unwrap().max_hp
        };
        assert_eq!(hero.hp, 40 + max_at(level) - max_at(1), "new levels add HP");
        assert_eq!(game.save.kalds, 100 + 7 * slimes);
        assert_eq!(
            u32::from(game.save.inventory[&ItemId::new("potion")]),
            1 + slimes,
            "each slime drops a potion"
        );
        let SceneView::Victory { rewards } = game.view().scene else {
            panic!("expected the rewards");
        };
        assert_eq!(rewards.level_ups[0].level, Some(level));
    }

    #[test]
    fn a_quest_item_left_by_the_fallen_stays_until_a_scene_takes_it() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        let core = QuestItemId::new("slime-core");

        finish(&mut game, Outcome::Victory, &[(40, 3)]);

        assert!(game.save.quest_items.contains(&core));
        assert!(
            game.save
                .inventory
                .keys()
                .all(|item| item.as_str() != "slime-core")
        );
        game.apply(&[StoryEffect::TakeQuestItem { item: core.clone() }]);
        assert!(!game.save.quest_items.contains(&core));
    }

    /// Walks to the road (winning the fight met there) and presses Enter:
    /// the scene that opens.
    fn look_on_the_road(game: &mut Game) -> Scene {
        if game.save.position.node.as_str() != "road" && walk(game, "road").is_some() {
            finish(game, Outcome::Victory, &[(40, 3)]);
            game.act(GameCommand::Next).unwrap();
        }
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.scene.clone()
    }

    #[test]
    fn looking_around_reads_every_thought_of_the_place_in_order_then_closes() {
        let mut game = new_game();
        let line = |n: usize| -> Scene {
            Scene::Thought {
                lines: vec![
                    "thought-field-road-alone-1".to_owned(),
                    "thought-field-road-alone-2".to_owned(),
                ],
                line: n,
            }
        };

        assert_eq!(look_on_the_road(&mut game), line(0));
        game.act(GameCommand::Next).unwrap();
        assert_eq!(game.scene, line(1));
        game.act(GameCommand::Next).unwrap();
        assert_eq!(game.scene, Scene::Map);
        assert_eq!(
            look_on_the_road(&mut game),
            line(0),
            "and again from the start"
        );
    }

    /// Walks to `node`, winning the fight met there: the scene after.
    fn arrive_at(game: &mut Game, node: &str) -> Scene {
        if walk(game, node).is_some() {
            let party = vec![(40, 3); game.save.party.len()];
            finish(game, Outcome::Victory, &party);
            game.act(GameCommand::Next).unwrap();
        }
        game.scene.clone()
    }

    #[test]
    fn a_party_talk_plays_on_arrival_once_and_looking_shows_the_thoughts() {
        let mut game = new_game();
        let talk = Scene::Dialogue {
            dialogue: DialogueId::new("road-chat"),
            line: 0,
        };
        // Without Bea its moment has not come.
        assert_eq!(arrive_at(&mut game, "road"), Scene::Map);
        arrive_at(&mut game, "home");
        game.apply(&[StoryEffect::Join {
            hero: crate::HeroId::new("bea"),
            level: None,
            guest: false,
            skills: None,
        }]);

        assert_eq!(arrive_at(&mut game, "road"), talk);
        while game.scene != Scene::Map {
            game.act(GameCommand::Next).unwrap();
        }
        assert_eq!(
            look_on_the_road(&mut game),
            Scene::Thought {
                lines: vec!["thought-field-road-bea-1".to_owned()],
                line: 0
            }
        );
        game.act(GameCommand::Next).unwrap();
        arrive_at(&mut game, "home");
        assert_eq!(arrive_at(&mut game, "road"), Scene::Map, "only once");
    }

    /// Sizes of the groups met walking back and forth from home.
    fn group_sizes(game: &mut Game) -> BTreeSet<usize> {
        let mut sizes = BTreeSet::new();
        for _ in 0..80 {
            for node in ["road", "home"] {
                if let Some(order) = walk(game, node) {
                    sizes.insert(order.setup.encounter.enemies.len());
                    let party = vec![(100, 10); game.save.party.len()];
                    finish(game, Outcome::Victory, &party);
                    game.act(GameCommand::Next).unwrap();
                }
                while game.scene != Scene::Map {
                    game.act(GameCommand::Next).unwrap();
                }
            }
        }
        sizes
    }

    #[test]
    fn a_trail_draws_only_the_groups_that_fit_the_party() {
        let mut game = new_game();
        assert_eq!(
            group_sizes(&mut game),
            [1, 2, 3].into(),
            "a party of one: up to 3"
        );

        for hero in ["bea", "ann", "bea"] {
            let joined = HeroState::new(&game.world, &crate::HeroId::new(hero), 1);
            game.save.party.push(joined);
        }
        assert!(
            group_sizes(&mut game).contains(&4),
            "a party of four meets four"
        );
    }

    #[test]
    fn a_hero_who_leaves_comes_back_as_they_were_and_a_guest_acts_alone() {
        let mut game = new_game();
        let bea = crate::HeroId::new("bea");
        game.apply(&[StoryEffect::Join {
            hero: bea.clone(),
            level: Some(3),
            guest: false,
            skills: None,
        }]);
        assert_eq!(game.save.party[1].level, 3);

        game.apply(&[StoryEffect::Leave { hero: bea.clone() }]);
        assert_eq!(game.save.party.len(), 1);
        game.apply(&[StoryEffect::Join {
            hero: bea,
            level: Some(9),
            guest: true,
            skills: None,
        }]);

        let back = &game.save.party[1];
        assert_eq!(back.level, 3, "a returning hero keeps their level");
        assert!(game.world.hero_setup(back).unwrap().guest);
    }

    #[test]
    fn the_story_can_move_the_party_and_queue_a_scene() {
        let mut game = new_game();
        game.apply(&[
            StoryEffect::Travel {
                to: position("cave", "entry"),
            },
            StoryEffect::Scene {
                dialogue: DialogueId::new("found-chest"),
            },
        ]);
        game.arrive();

        assert_eq!(game.save.position, position("cave", "entry"));
        assert!(game.progress.explored.contains(&position("cave", "entry")));
        assert!(
            matches!(&game.scene, Scene::Dialogue { dialogue, .. } if dialogue.as_str() == "found-chest")
        );
    }

    /// A game at the Guild's board, once the road is won, at `rank`.
    fn at_the_board(rank: Option<Rank>) -> Game {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "board");
        if let Some(rank) = rank {
            game.apply(&[StoryEffect::SetRank { rank }]);
        }
        game
    }

    fn accept(game: &mut Game, quest: &str) -> Result<Option<BattleOrder>, GameError> {
        game.act(GameCommand::AcceptQuest {
            quest: QuestId::new(quest),
        })
    }

    fn board_entries(game: &Game) -> Vec<crate::view::BoardEntry> {
        let SceneView::Board { entries } = game.view().scene else {
            panic!("no board");
        };
        entries
    }

    #[test]
    fn a_board_posts_the_players_rank_and_one_mission_is_under_way_at_a_time() {
        let mut game = at_the_board(None);
        assert_eq!(game.act(GameCommand::Board), Err(GameError::Unregistered));
        game.apply(&[StoryEffect::SetRank { rank: Rank::Bronze }]);
        game.act(GameCommand::Board).unwrap();

        let mut posted: Vec<String> = board_entries(&game)
            .iter()
            .map(|e| e.quest.to_string())
            .collect();
        posted.sort();
        assert_eq!(
            posted,
            ["big-jellies", "jellies"],
            "the story's are not posted"
        );
        assert_eq!(accept(&mut game, "jellies"), Ok(None));
        assert_eq!(accept(&mut game, "jellies"), Err(GameError::QuestTaken));
        assert_eq!(accept(&mut game, "big-jellies"), Ok(None));
        assert_eq!(accept(&mut game, "nowhere"), Err(GameError::NotOnBoard));
        let active: Vec<String> = board_entries(&game)
            .iter()
            .filter(|e| e.active)
            .map(|e| e.quest.to_string())
            .collect();
        assert_eq!(active, ["big-jellies"]);
        assert_eq!(game.view().quests[0].count, 4);
    }

    #[test]
    fn a_promotion_draws_the_board_anew_with_a_piece_in_the_pay() {
        let mut game = at_the_board(Some(Rank::Bronze));
        game.act(GameCommand::Board).unwrap();
        accept(&mut game, "jellies").unwrap();
        game.act(GameCommand::Next).unwrap();
        game.apply(&[StoryEffect::SetRank { rank: Rank::Silver }]);
        game.act(GameCommand::Board).unwrap();

        let entries = board_entries(&game);
        assert_eq!(entries.len(), 1);
        let silver = &entries[0];
        assert_eq!(silver.quest.as_str(), "silver-jellies");
        assert_eq!((silver.kalds, silver.active), (50, false));
        assert_eq!(silver.equipment, Some(EquipmentId::new("sword")));
    }

    #[test]
    fn a_board_says_whom_a_mission_is_about_where_and_what_it_pays() {
        let mut game = at_the_board(Some(Rank::Bronze));
        game.act(GameCommand::Board).unwrap();
        let entries = board_entries(&game);
        let jellies = entries
            .iter()
            .find(|e| e.quest.as_str() == "jellies")
            .unwrap();

        assert_eq!((jellies.kalds, jellies.equipment.clone()), (20, None));
        assert_eq!(jellies.item.as_str(), "slime-jelly");
        assert_eq!(jellies.progress, 0);
        assert_eq!(
            jellies.targets,
            [crate::view::QuestTarget {
                monster: MonsterId::new("slime"),
                level: 1,
            }]
        );
        assert_ne!(jellies.places, []);
    }

    #[test]
    fn proofs_drop_only_for_the_board_mission_under_way_and_outlast_a_switch() {
        let mut game = at_the_board(Some(Rank::Bronze));
        let proofs = |game: &Game| {
            game.save
                .proofs
                .get(&QuestItemId::new("slime-jelly"))
                .copied()
                .unwrap_or(0)
        };
        // From the board home and back, beating the slimes on the way.
        let win = |game: &mut Game| {
            let mut slimes = 0;
            for node in ["road", "home", "road", "board"] {
                if let Some(order) = walk(game, node) {
                    slimes += u16::try_from(slimes_met(&order)).unwrap();
                    finish(game, Outcome::Victory, &[(100, 10)]);
                }
                while game.scene != Scene::Map {
                    game.act(GameCommand::Next).unwrap();
                }
            }
            slimes
        };
        assert!(win(&mut game) > 0);
        assert_eq!(proofs(&game), 0, "nothing drops with no mission under way");

        game.act(GameCommand::Board).unwrap();
        accept(&mut game, "big-jellies").unwrap();
        game.act(GameCommand::Next).unwrap();
        let slimes = win(&mut game);
        assert_eq!(
            proofs(&game),
            slimes.min(4),
            "one from each, up to the count"
        );

        game.act(GameCommand::Board).unwrap();
        accept(&mut game, "jellies").unwrap();
        assert_eq!(proofs(&game), slimes.min(4), "switching keeps the proofs");
    }

    #[test]
    fn handing_in_gives_up_the_proofs_pays_and_posts_another() {
        let mut game = at_the_board(Some(Rank::Bronze));
        game.act(GameCommand::Board).unwrap();
        accept(&mut game, "big-jellies").unwrap();
        let jelly = QuestItemId::new("slime-jelly");
        game.save.proofs.insert(jelly.clone(), 3);
        assert_eq!(game.act(GameCommand::HandIn), Err(GameError::ProofsMissing));

        game.save.proofs.insert(jelly.clone(), 5);
        let kalds = game.save.kalds;
        game.act(GameCommand::HandIn).unwrap();

        assert_eq!(game.save.proofs.get(&jelly), Some(&1));
        assert_eq!(game.save.kalds, kalds + 20);
        assert!(
            matches!(game.view().scene, SceneView::Paid { ref quest, .. } if quest.as_str() == "big-jellies")
        );
        game.act(GameCommand::Next).unwrap();
        let entries = board_entries(&game);
        assert_eq!(entries.len(), 2, "another takes its place");
        assert!(entries.iter().all(|e| !e.active));
        assert_eq!(game.view().quests, []);
    }

    #[test]
    fn a_box_opens_into_a_piece_of_its_list() {
        let mut game = new_game();
        game.save.boxes.insert(BoxId::new("crate"), 1);

        game.act(GameCommand::OpenBox {
            id: BoxId::new("crate"),
        })
        .unwrap();

        assert!(game.save.boxes.is_empty());
        assert_eq!(game.save.bag.get(&EquipmentId::new("sword")), Some(&1));
        assert!(matches!(game.scene, Scene::Found(_)));
        game.act(GameCommand::Next).unwrap();
        assert_eq!(
            game.act(GameCommand::OpenBox {
                id: BoxId::new("crate"),
            }),
            Err(GameError::NotOwned)
        );
    }

    #[test]
    fn a_story_mission_pays_its_ranks_reward_and_its_boxes() {
        let mut game = new_game();
        let herbs = QuestId::new("herbs");
        game.apply(&[StoryEffect::StartQuest {
            quest: herbs.clone(),
            progress: 4,
        }]);
        let mut rewards = Rewards::default();
        let kalds = game.save.kalds;

        game.advance_quest(&herbs, 1, &mut rewards);

        assert_eq!(rewards.kalds, 20);
        assert_eq!(game.save.kalds, kalds + 20);
        assert_eq!(rewards.boxes, [BoxId::new("crate")]);
        assert_eq!(game.save.boxes.get(&BoxId::new("crate")), Some(&1));
    }

    #[test]
    fn kills_advance_a_mission_play_its_scene_and_pay_it_once() {
        let mut game = new_game();
        let slimes = QuestId::new("slimes");
        game.apply(&[StoryEffect::StartQuest {
            quest: slimes.clone(),
            progress: 0,
        }]);
        let mut scenes = 0;
        let mut paid = None;
        for _ in 0..20 {
            for node in ["road", "home"] {
                if walk(&mut game, node).is_some() {
                    let before = game.save.kalds;
                    finish(&mut game, Outcome::Victory, &[(100, 10)]);
                    if let SceneView::Victory { rewards } = game.view().scene
                        && rewards.quests_done == [slimes.clone()]
                    {
                        paid = Some(game.save.kalds - before);
                    }
                    game.act(GameCommand::Next).unwrap();
                }
                while game.scene != Scene::Map {
                    if matches!(&game.scene, Scene::Dialogue { dialogue, .. } if dialogue.as_str() == "found-chest")
                    {
                        scenes += 1;
                    }
                    game.act(GameCommand::Next).unwrap();
                }
            }
        }

        assert!(game.save.quests_done.contains(&slimes));
        assert!(!game.save.quests.contains_key(&slimes));
        assert!(
            paid.is_some_and(|kalds| kalds >= 20),
            "the pay comes with the rewards"
        );
        assert_eq!(scenes, 1, "the mission's scene plays once");
    }

    #[test]
    fn an_enemy_that_fled_gives_nothing() {
        let mut game = new_game();
        let slimes = slimes_met(&walk(&mut game, "road").unwrap());
        let all: Vec<usize> = (0..usize::try_from(slimes).unwrap()).collect();
        let inventory = game.save.inventory.clone();

        game.finish_battle(Outcome::Victory, &after(&[(100, 10)]), &inventory, &all);

        assert_eq!(game.save.kalds, 100);
        assert_eq!(game.save.party[0].xp, 0);
        let SceneView::Victory { rewards } = game.view().scene else {
            panic!("expected the rewards");
        };
        assert_eq!(rewards.xp, 0);
    }

    #[test]
    fn a_knocked_out_hero_gets_up_with_1_hp_and_no_experience() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();

        finish(&mut game, Outcome::Victory, &[(0, 0)]);

        let hero = &game.save.party[0];
        assert_eq!((hero.hp, hero.level, hero.xp), (1, 1, 0));
    }

    #[test]
    fn a_multiplayer_defeat_heals_and_returns_to_the_temple() {
        let world = world();
        let explored = ["home", "road"].map(|node| position("field", node));
        let mut game = Game::new(
            Arc::clone(&world),
            GameMode::Multiplayer,
            Progress {
                epoch: 0,
                flags: BTreeSet::new(),
                explored: explored.into_iter().collect(),
                ..Progress::default()
            },
            Save::new(&world, 1),
        );
        walk(&mut game, "road").unwrap();

        finish(&mut game, Outcome::Defeat, &[(0, 0)]);

        assert_eq!(game.save.position, position("field", "home"));
        assert_eq!(game.save.party[0].hp, 100);
        assert_eq!(game.view().scene, SceneView::Defeat);
    }

    #[test]
    fn a_campaign_defeat_is_a_game_over_back_to_the_last_auto_save() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        let kalds_at_start = 100;
        assert!(game.save.kalds > kalds_at_start);
        game.apply(&[StoryEffect::SetFlag {
            flag: Flag::new("later"),
        }]);

        walk(&mut game, "home").unwrap();
        finish(&mut game, Outcome::Defeat, &[(0, 0)]);
        assert_eq!(game.view().scene, SceneView::GameOver);
        assert_eq!(game.act(GameCommand::Next), Ok(None));

        assert_eq!(game.save.position, position("field", "home"));
        assert_eq!(
            game.save.kalds, kalds_at_start,
            "back to the new game's save"
        );
        assert!(!game.progress.has(&Flag::new("later")), "and its story");
    }

    #[test]
    fn a_boss_saved_before_it_starts_again_after_a_game_over() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "elder");
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.act(GameCommand::Next).unwrap();
        game.act(GameCommand::Choose { index: 1 }).unwrap().unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        let boss = game.act(GameCommand::Next).unwrap().unwrap();

        finish(&mut game, Outcome::Defeat, &[(0, 0)]);
        let again = game.act(GameCommand::Next).unwrap();

        assert_eq!(again, Some(boss), "the same boss battle, from its start");
        assert!(game.in_battle());
    }

    #[test]
    fn a_battle_plays_its_own_music_and_the_place_its_own_otherwise() {
        let mut game = new_game();
        assert_eq!(game.view().music, Some(MusicId::new("field-theme")));
        game.apply(&[StoryEffect::Battle {
            monsters: vec![MonsterId::new("slime")],
            boss: true,
            music: Some(MusicId::new("boss-theme")),
            on_win: Vec::new(),
            on_escape: Vec::new(),
        }]);
        assert_eq!(game.view().music, Some(MusicId::new("boss-theme")));

        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();

        assert_eq!(game.view().music, Some(MusicId::new("field-theme")));
    }

    #[test]
    fn a_battle_without_music_keeps_the_place_playing() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();

        assert!(game.in_battle());
        assert_eq!(game.view().music, Some(MusicId::new("field-theme")));
    }

    #[test]
    fn a_game_over_at_a_story_boss_comes_back_before_its_scene() {
        let mut game = new_game();
        let order = game.apply(&[
            StoryEffect::SetFlag {
                flag: Flag::new("ambushed"),
            },
            StoryEffect::Battle {
                monsters: vec![MonsterId::new("slime")],
                boss: true,
                music: None,
                on_win: Vec::new(),
                on_escape: Vec::new(),
            },
        ]);
        assert!(order.is_some());

        finish(&mut game, Outcome::Defeat, &[(0, 0)]);

        assert_eq!(game.act(GameCommand::Next), Ok(None), "free to prepare");
        assert!(
            !game.progress.has(&Flag::new("ambushed")),
            "the scene plays again"
        );
        assert!(!game.in_battle());
    }

    #[test]
    fn a_fixed_fight_is_won_once_and_its_story_applies_at_once() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "gate");

        let order = game.act(GameCommand::Interact { ambush: false }).unwrap();
        assert!(order.is_some());
        finish(&mut game, Outcome::Victory, &[(100, 10)]);

        assert!(game.progress.has(&Flag::new("gate-won")));
        assert_eq!(
            game.save.party.len(),
            2,
            "bea joined before the rewards closed"
        );
        assert_eq!(game.save.party[1].level, game.save.party[0].level);
        game.act(GameCommand::Next).unwrap();
        assert_eq!(
            game.act(GameCommand::Interact { ambush: false }),
            Err(GameError::NothingHere)
        );
        walk(&mut game, "road");
        // With Bea along, the road's conversation plays first.
        while game.scene != Scene::Map {
            game.act(GameCommand::Next).unwrap();
        }
        assert!(
            walk(&mut game, "secret").is_none(),
            "the won fight opened the trail"
        );
    }

    #[test]
    fn an_arrival_scene_plays_once_and_a_chest_opens_once() {
        let mut game = new_game();
        let slimes = slimes_met(&walk(&mut game, "road").unwrap());
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();

        walk(&mut game, "chest");
        assert!(matches!(game.view().scene, SceneView::Dialogue { .. }));
        assert_eq!(
            game.act(GameCommand::Interact { ambush: false }),
            Err(GameError::Busy)
        );
        game.act(GameCommand::Next).unwrap();
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.act(GameCommand::Next).unwrap();

        assert_eq!(game.save.kalds, 150 + 7 * slimes);
        assert_eq!(game.save.bag[&EquipmentId::new("sword")], 1);
        assert_eq!(
            game.act(GameCommand::Interact { ambush: false }),
            Err(GameError::NothingHere)
        );
        walk(&mut game, "road");
        walk(&mut game, "chest");
        assert_eq!(game.view().scene, SceneView::Map, "the scene played once");
    }

    #[test]
    fn a_dialogue_waits_for_its_answer_and_answers_have_effects() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "elder");
        game.act(GameCommand::Interact { ambush: false }).unwrap();

        assert_eq!(
            game.act(GameCommand::Choose { index: 0 }),
            Err(GameError::Busy),
            "answers come after the last line"
        );
        game.act(GameCommand::Next).unwrap();
        assert!(matches!(
            game.view().scene,
            SceneView::Dialogue { choices: 2, .. }
        ));
        assert_eq!(game.act(GameCommand::Next), Err(GameError::Busy));
        assert_eq!(
            game.act(GameCommand::Choose { index: 5 }),
            Err(GameError::NoSuchChoice)
        );
        let kalds = game.save.kalds;
        assert!(
            game.act(GameCommand::Choose { index: 0 })
                .unwrap()
                .is_none()
        );
        assert_eq!(game.save.kalds, kalds + 5);

        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.act(GameCommand::Next).unwrap();
        assert!(
            game.act(GameCommand::Choose { index: 1 })
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn a_closed_trail_with_a_notice_tells_what_comes_first() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        win(&mut game);

        assert_eq!(walk(&mut game, "secret"), None);
        assert_eq!(game.scene, Scene::Notice("notice-gate-first".to_owned()));
        assert_eq!(game.save.position, position("field", "road"), "no walking");
        game.act(GameCommand::Next).unwrap();
        assert_eq!(game.scene, Scene::Map);
    }

    /// A game whose starting point is an inn of `price` per member.
    fn game_at_an_inn(price: u32) -> Game {
        let mut world = (*world()).clone();
        if let Some(home) = world
            .map
            .instances
            .get_mut(&crate::InstanceId::new("field"))
            .and_then(|field| field.nodes.get_mut(&NodeId::new("home")))
        {
            home.kind = NodeKind::Inn { price };
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        Game::new(world, GameMode::Campaign, Progress::default(), save)
    }

    #[test]
    fn an_inn_charges_each_member_heals_and_leaves_the_party_well_rested() {
        let mut game = game_at_an_inn(300);
        let members = u32::try_from(game.save.party.len()).unwrap();
        game.save.kalds = 300 * members + 7;
        game.save.party[0].hp = 1;

        game.act(GameCommand::Interact { ambush: false }).unwrap();

        assert_eq!(game.save.kalds, 7);
        assert_eq!(game.scene, Scene::Slept);
        let hero = &game.save.party[0];
        assert!(hero.hp > 1);
        assert_eq!(hero.well_rested, Some(engine::WELL_RESTED_TICKS));
    }

    #[test]
    fn an_inn_turns_away_a_party_short_of_kalds() {
        let mut game = game_at_an_inn(300);
        game.save.kalds = 299;

        assert_eq!(
            game.act(GameCommand::Interact { ambush: false }),
            Err(GameError::NotEnoughKalds)
        );
        assert_eq!(game.save.party[0].well_rested, None);
    }

    #[test]
    fn a_rest_carries_into_the_battle_and_keeps_what_is_left() {
        let mut game = new_game();
        game.save.party[0].well_rested = Some(500);
        let order = walk(&mut game, "road").unwrap();
        assert_eq!(order.setup.encounter.party[0].well_rested, Some(500));

        let inventory = game.save.inventory.clone();
        let left = HeroAfter {
            hp: 40,
            mp: 3,
            well_rested: Some(120),
        };
        game.finish_battle(Outcome::Victory, &[left], &inventory, &[]);

        assert_eq!(game.save.party[0].well_rested, Some(120));
    }

    #[test]
    fn a_closed_trail_with_a_scene_plays_it_instead_and_shows_on_the_map() {
        let mut world = (*world()).clone();
        let field = world
            .map
            .instances
            .get_mut(&crate::InstanceId::new("field"))
            .unwrap();
        for trail in &mut field.trails {
            if trail.b.as_str() == "secret" {
                trail.closed_notice = None;
                trail.closed_scene = Some(DialogueId::new("road-chat"));
            }
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        let mut game = Game::new(world, GameMode::Campaign, Progress::default(), save);
        walk(&mut game, "road");
        if game.in_battle() {
            win(&mut game);
        }

        let secret = game
            .view()
            .instance
            .trails
            .into_iter()
            .find(|t| t.b.as_str() == "secret");
        assert!(secret.is_some_and(|t| !t.open));
        assert_eq!(walk(&mut game, "secret"), None);
        assert_eq!(
            game.scene,
            Scene::Dialogue {
                dialogue: DialogueId::new("road-chat"),
                line: 0
            }
        );
        assert_eq!(game.save.position, position("field", "road"), "no walking");
    }

    #[test]
    fn a_node_the_story_keeps_closed_still_shows_and_says_the_way_is_closed() {
        let mut world = (*world()).clone();
        let field = world
            .map
            .instances
            .get_mut(&crate::InstanceId::new("field"))
            .unwrap();
        if let Some(gate) = field.nodes.get_mut(&NodeId::new("gate")) {
            gate.when.requires = vec![Flag::new("never")];
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        let mut game = Game::new(world, GameMode::Campaign, Progress::default(), save);
        if walk(&mut game, "road").is_some() {
            win(&mut game);
        }

        let view = game.view().instance;
        let shown = view.nodes.iter().find(|n| n.id.as_str() == "gate");
        assert!(shown.is_some_and(|n| n.closed), "shown, marked closed");
        assert!(
            view.trails
                .iter()
                .any(|t| t.b.as_str() == "gate" && !t.open)
        );
        assert_eq!(walk(&mut game, "gate"), None);
        assert_eq!(game.scene, Scene::Notice(WAY_CLOSED.to_owned()));
    }

    #[test]
    fn a_fight_whose_foes_are_not_there_yet_leaves_its_place_open_and_empty() {
        let mut world = (*world()).clone();
        let field = world
            .map
            .instances
            .get_mut(&crate::InstanceId::new("field"))
            .unwrap();
        if let Some(node) = field.nodes.get_mut(&NodeId::new("gate"))
            && let NodeKind::Battle { when, .. } = &mut node.kind
        {
            when.requires = vec![Flag::new("hunt")];
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        let mut game = Game::new(world, GameMode::Campaign, Progress::default(), save);
        game.save.position = position("field", "gate");
        game.explore();

        assert_eq!(game.interact(false), Err(GameError::NothingHere));
        let shown = game
            .view()
            .instance
            .nodes
            .into_iter()
            .find(|n| n.id.as_str() == "gate");
        assert!(shown.is_some_and(|n| !n.closed
            && n.kind
                == Some(NodeKindView::Battle {
                    boss: false,
                    done: true
                })));

        game.progress.flags.insert(Flag::new("hunt"));
        assert!(
            game.interact(false).unwrap().is_some(),
            "the hunt brings them"
        );
    }

    #[test]
    fn the_wiki_knows_a_scene_once_it_shows() {
        let mut game = new_game();
        game.scene = Scene::Dialogue {
            dialogue: DialogueId::new("found-chest"),
            line: 0,
        };

        game.learn();

        assert!(
            game.progress
                .known
                .dialogues
                .contains(&DialogueId::new("found-chest"))
        );
    }

    #[test]
    fn the_wiki_knows_a_scene_played_before_scenes_were_noted() {
        let game = new_game();
        let setter = game
            .world
            .map
            .dialogues
            .iter()
            .find_map(|(id, def)| {
                def.effects.iter().find_map(|effect| match effect {
                    StoryEffect::SetFlag { flag } => Some((id.clone(), flag.clone())),
                    _ => None,
                })
            })
            .expect("the test world has a scene that sets a flag");
        let mut progress = game.progress.clone();
        progress.known.dialogues.clear();
        progress.flags.insert(setter.1);

        let game = Game::new(
            Arc::clone(&game.world),
            GameMode::Campaign,
            progress,
            game.save.clone(),
        );

        assert!(game.progress.known.dialogues.contains(&setter.0));
    }

    #[test]
    fn the_wiki_knows_what_was_fought_held_and_learned_even_after_a_game_over() {
        let mut game = new_game();
        assert!(game.progress.known.items.contains(&ItemId::new("potion")));
        assert!(game.progress.known.monsters.is_empty());

        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Defeat, &[(0, 0)]);
        game.act(GameCommand::Next).unwrap();
        game.save.party[0].level = 5;
        game.learn();

        assert!(
            game.progress
                .known
                .monsters
                .contains(&MonsterId::new("slime"))
        );
        assert!(
            !game.progress.known.actions.is_empty(),
            "the party's own actions"
        );
    }

    #[test]
    fn a_save_left_in_a_place_that_no_longer_exists_comes_back_to_the_last_town() {
        let world = world();
        let mut save = Save::new(&world, 1);
        save.last_town = Some(position("field", "home"));
        save.position = position("field", "torn-down");
        save.temple = position("cave", "gone");

        let game = Game::new(world, GameMode::Campaign, Progress::default(), save);

        assert_eq!(game.save.position, position("field", "home"));
        assert_eq!(game.save.temple, position("field", "home"));
    }

    #[test]
    fn walking_through_a_town_remembers_its_main_point() {
        let mut game = new_game();
        walk(&mut game, "road");

        assert_eq!(game.save.last_town, Some(position("field", "home")));
    }

    #[test]
    fn a_guest_enters_each_battle_with_its_own_items_never_the_bag() {
        let mut game = new_game();
        game.apply(&[StoryEffect::Join {
            hero: crate::HeroId::new("bea"),
            level: None,
            guest: true,
            skills: None,
        }]);
        let world = Arc::clone(&game.world);
        let bea = game
            .save
            .party
            .iter()
            .find(|h| h.hero.as_str() == "bea")
            .unwrap();

        let setup = world.hero_setup(bea).unwrap();

        assert_eq!(setup.items, BTreeMap::from([(ItemId::new("potion"), 1)]));
        let ann = world.hero_setup(&game.save.party[0]).unwrap();
        assert!(ann.items.is_empty(), "the party's own heroes share the bag");
    }

    #[test]
    fn a_guest_fights_with_the_skills_its_scene_names_for_that_stay() {
        let mut game = new_game();
        let potion = engine::ActionId::new("potion");
        let join = |skills| StoryEffect::Join {
            hero: crate::HeroId::new("bea"),
            level: None,
            guest: true,
            skills,
        };
        game.apply(&[join(Some(vec![potion.clone()]))]);
        let skills_now = |game: &Game| {
            let bea = game
                .save
                .party
                .iter()
                .find(|h| h.hero.as_str() == "bea")
                .unwrap();
            game.world.hero_skills(bea)
        };
        assert!(skills_now(&game).contains_key(&potion));

        game.apply(&[StoryEffect::Leave {
            hero: crate::HeroId::new("bea"),
        }]);
        game.apply(&[join(None)]);

        assert!(
            !skills_now(&game).contains_key(&potion),
            "another stay, its own skills"
        );
    }

    #[test]
    fn a_hero_with_gambits_of_its_own_follows_them_not_its_classs() {
        let mut world = (*world()).clone();
        let own = vec![engine::Gambit {
            who: engine::GambitSubject::Foe,
            when: engine::GambitCondition::Any,
            act: engine::AiAct::Attack,
        }];
        if let Some(bea) = world.map.heroes.get_mut(&crate::HeroId::new("bea")) {
            bea.gambits.clone_from(&own);
        }
        let world = Arc::new(world);
        let bea = HeroState::new(&world, &crate::HeroId::new("bea"), 1);
        let ann = HeroState::new(&world, &crate::HeroId::new("ann"), 1);

        let gambits = |hero: &HeroState| match world.hero_setup(hero).unwrap().ai {
            Some(engine::Ai::Gambits(gambits)) => gambits,
            _ => Vec::new(),
        };

        assert_eq!(gambits(&bea), own);
        assert_ne!(gambits(&ann), own, "the class's gambits");
    }

    #[test]
    fn a_guest_keeps_its_own_gear_and_skills() {
        let mut game = new_game();
        game.apply(&[StoryEffect::Join {
            hero: crate::HeroId::new("bea"),
            level: None,
            guest: true,
            skills: None,
        }]);
        let bea = u8::try_from(game.save.party.len() - 1).unwrap();

        let equip = game.act(GameCommand::Equip {
            hero: bea,
            slot: Slot::RightHand,
            id: None,
        });
        let raise = game.act(GameCommand::RaiseSkill {
            hero: bea,
            skill: crate::SkillId::new("strike"),
            pick: 0,
        });

        assert_eq!(equip, Err(GameError::Guest));
        assert_eq!(raise, Err(GameError::Guest));
    }

    #[test]
    fn a_tool_bought_once_opens_its_secret_trail_for_good() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        win(&mut game);
        let den = || GameCommand::Move {
            node: NodeId::new("den"),
        };
        assert_eq!(game.act(den()), Ok(None));
        assert_eq!(game.scene, Scene::Notice("tool-rope.needed".to_owned()));
        game.act(GameCommand::Next).unwrap();

        walk(&mut game, "shop");
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        let rope = ShopGood::Tool {
            id: ToolId::new("rope"),
        };
        let buy = |count| GameCommand::Buy {
            good: rope.clone(),
            count,
        };
        assert_eq!(game.act(buy(2)), Err(GameError::BagFull));
        game.act(buy(1)).unwrap();
        assert_eq!(game.act(buy(1)), Err(GameError::BagFull), "one is enough");
        assert_eq!(
            game.act(GameCommand::Sell {
                good: rope.clone(),
                count: 1
            }),
            Err(GameError::NotForSale)
        );
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "road");

        assert_eq!(game.act(den()), Ok(None));
    }

    #[test]
    fn two_daggers_go_in_both_hands_the_second_at_half_its_attack() {
        let mut game = new_game();
        let dagger = EquipmentId::new("dagger");
        let sword = EquipmentId::new("sword");
        for piece in [&dagger, &dagger, &sword] {
            game.add_equipment(piece);
        }
        let equip = |game: &mut Game, slot, id: &EquipmentId| {
            game.act(GameCommand::Equip {
                hero: 0,
                slot,
                id: Some(id.clone()),
            })
        };
        let bare = game.world.hero_stats(&game.save.party[0]).unwrap();

        // Nothing to pair it with yet.
        assert_eq!(
            equip(&mut game, Slot::LeftHand, &dagger),
            Err(GameError::CannotEquip)
        );
        equip(&mut game, Slot::RightHand, &dagger).unwrap();
        equip(&mut game, Slot::LeftHand, &dagger).unwrap();
        let armed = game.world.hero_stats(&game.save.party[0]).unwrap();
        assert_eq!(armed.equipment.weapon_attack, 8 + 4);
        assert_eq!(armed.attributes.agility, bare.attributes.agility + 3 + 3);
        // A sword in the right hand sends the left dagger back to the bag.
        equip(&mut game, Slot::RightHand, &sword).unwrap();
        assert_eq!(game.save.party[0].gear.get(&Slot::LeftHand), None);
        assert_eq!(game.save.bag.get(&dagger), Some(&2));

        // Emptying the right hand does the same.
        equip(&mut game, Slot::RightHand, &dagger).unwrap();
        equip(&mut game, Slot::LeftHand, &dagger).unwrap();
        game.act(GameCommand::Equip {
            hero: 0,
            slot: Slot::RightHand,
            id: None,
        })
        .unwrap();
        assert!(game.save.party[0].gear.is_empty());
        assert_eq!(game.save.bag.get(&dagger), Some(&2));
    }

    #[test]
    fn the_shop_buys_sells_and_the_bag_equips() {
        let mut game = new_game();
        let slimes = slimes_met(&walk(&mut game, "road").unwrap());
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "shop");
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        let sword = ShopGood::Equipment {
            id: EquipmentId::new("sword"),
        };

        assert_eq!(
            game.act(GameCommand::Buy {
                good: sword.clone(),
                count: 2
            }),
            Err(GameError::NotEnoughKalds)
        );
        game.act(GameCommand::Buy {
            good: sword.clone(),
            count: 1,
        })
        .unwrap();
        assert_eq!(game.save.kalds, 100 + 7 * slimes - 60);
        game.act(GameCommand::Equip {
            hero: 0,
            slot: Slot::RightHand,
            id: Some(EquipmentId::new("sword")),
        })
        .unwrap();
        assert!(game.save.bag.is_empty());
        let stats = game.world.hero_stats(&game.save.party[0]).unwrap();
        let mut bare = stats;
        bare.equipment.weapon_attack = 0;
        // The sword's 12 Atk counts 2.6 times (the sum is rounded down).
        let attack = game.view().party[0].stats.attack;
        assert_eq!(attack, stats.attack(true));
        assert!(
            (31..=32).contains(&(attack - bare.attack(true))),
            "{attack}"
        );
        assert_eq!(
            game.act(GameCommand::Sell {
                good: sword.clone(),
                count: 1
            }),
            Err(GameError::NotOwned),
            "a worn sword is not in the bag"
        );
        game.act(GameCommand::Equip {
            hero: 0,
            slot: Slot::RightHand,
            id: None,
        })
        .unwrap();
        game.act(GameCommand::Sell {
            good: sword,
            count: 1,
        })
        .unwrap();
        assert_eq!(
            game.save.kalds,
            100 + 7 * slimes - 60 + 12,
            "a fifth of the listed 60"
        );
    }

    #[test]
    fn a_potion_heals_outside_battle_but_not_a_healthy_hero() {
        let mut game = new_game();
        let potion = ItemId::new("potion");
        let use_potion = |game: &mut Game| {
            game.act(GameCommand::UseItem {
                item: ItemId::new("potion"),
                hero: 0,
            })
        };

        assert_eq!(use_potion(&mut game), Err(GameError::NotUsableHere));
        game.save.party[0].hp = 30;
        use_potion(&mut game).unwrap();

        assert_eq!(game.save.party[0].hp, 100);
        assert!(!game.save.inventory.contains_key(&potion));
        assert_eq!(use_potion(&mut game), Err(GameError::NotOwned));
    }

    #[test]
    fn exits_lead_to_another_instance() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "stairs");

        game.act(GameCommand::Interact { ambush: false }).unwrap();

        assert_eq!(game.save.position, position("cave", "entry"));
        assert_eq!(game.view().instance.id.as_str(), "cave");
    }

    #[test]
    fn the_fog_shows_neighbors_without_their_content() {
        let game = new_game();

        let view = game.view();
        let road = view.instance.nodes.iter().find(|n| n.id.as_str() == "road");

        assert_eq!(view.instance.nodes.len(), 2, "home and its only neighbor");
        assert_eq!(
            road.map(|n| (n.fog, n.kind.clone())),
            Some((Fog::Glimpsed, None))
        );
        assert_eq!(view.instance.trails.len(), 1);
        assert_eq!(
            view.world_map
                .iter()
                .map(|square| square.place.as_ref().map(|place| place.current))
                .collect::<Vec<_>>(),
            [Some(true)],
            "the field is a square, the cave underground is not"
        );
    }

    #[test]
    fn multiplayer_cannot_pass_where_the_campaign_has_not_been() {
        let world = world();
        let mut game = Game::new(
            Arc::clone(&world),
            GameMode::Multiplayer,
            Progress {
                epoch: 0,
                flags: BTreeSet::new(),
                explored: BTreeSet::from([position("field", "home")]),
                ..Progress::default()
            },
            Save::new(&world, 1),
        );

        assert_eq!(
            game.act(GameCommand::Move {
                node: NodeId::new("road")
            }),
            Err(GameError::Barrier)
        );
        let view = game.view();
        assert_eq!(
            view.instance
                .nodes
                .iter()
                .find(|n| n.id.as_str() == "road")
                .map(|n| n.fog),
            Some(Fog::Barrier)
        );
        assert!(matches!(
            view.instance.nodes[0].kind,
            Some(NodeKindView::Temple)
        ));
    }

    #[test]
    fn the_save_resumes_the_same_random_sequence() {
        let mut game = new_game();
        let first = walk(&mut game, "road").unwrap();
        let saved = game.save();

        let mut again = Game::new(
            world(),
            GameMode::Campaign,
            Progress::default(),
            Save::new(&world(), 1),
        );
        let replay = walk(&mut again, "road").unwrap();

        assert_eq!(first.seed, replay.seed);
        assert_eq!(saved.rng, again.save().rng);
    }

    fn resume(game: &Game) -> Game {
        Game::new(world(), game.mode, game.progress.clone(), game.save())
    }

    #[test]
    fn a_battle_left_unfinished_resumes_where_it_was() {
        let mut game = new_game();
        let order = walk(&mut game, "road").unwrap();
        let hp = game.save.party[0].hp;
        let mut battle = Battle::new(order.setup, order.seed, PartyControl::Player).unwrap();
        for _ in 0..40 {
            battle.step();
        }
        game.record_battle(battle.record());

        let mut resumed = resume(&game);

        assert!(matches!(resumed.view().scene, SceneView::Battle));
        let again = resumed.battle_order().unwrap();
        assert_eq!(again.record.ticks, 40);
        let rebuilt = Battle::replay(again.setup, again.seed, PartyControl::Player, &again.record);
        assert_eq!(rebuilt.unwrap().record(), battle.record());
        assert_eq!(
            resumed.act(GameCommand::Move {
                node: NodeId::new("home")
            }),
            Err(GameError::Busy),
            "no walking away from it"
        );
        finish(&mut resumed, Outcome::Victory, &[(hp - 1, 10)]);
        assert_eq!(resumed.save().battle, None);
        assert_eq!(resume(&resumed).battle_order(), None);
    }

    #[test]
    fn a_follow_up_battle_waiting_behind_the_rewards_survives_a_resume() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "elder");
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.act(GameCommand::Next).unwrap();
        game.act(GameCommand::Choose { index: 1 }).unwrap().unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        assert!(matches!(game.view().scene, SceneView::Victory { .. }));

        let resumed = resume(&game);
        let order = resumed.battle_order().unwrap();

        assert_eq!(order.setup.encounter.enemies.len(), 2);
        assert_eq!(game.act(GameCommand::Next).unwrap(), Some(order));
    }

    #[test]
    fn gathering_draws_a_fight_and_counts_once_it_is_won() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        win(&mut game);
        walk(&mut game, "herb-bed");
        let herbs = QuestId::new("herbs");
        let gather = |game: &mut Game| game.act(GameCommand::Interact { ambush: false });
        assert_eq!(
            gather(&mut game),
            Err(GameError::NothingHere),
            "not without the mission"
        );
        game.apply(&[StoryEffect::StartQuest {
            quest: herbs.clone(),
            progress: 0,
        }]);

        assert!(gather(&mut game).unwrap().is_some(), "a fight");
        assert_eq!(game.save.quests[&herbs], 0, "nothing before it is won");
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        assert_eq!(game.save.quests[&herbs], 3);
        game.act(GameCommand::Next).unwrap();

        gather(&mut game).unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        assert!(game.save.quests_done.contains(&herbs), "5 of 5");
        let SceneView::Victory { rewards } = game.view().scene else {
            panic!("expected the rewards");
        };
        assert_eq!(rewards.gathered, vec![(herbs.clone(), 3)]);
        assert_eq!(rewards.quests_done, vec![herbs]);
    }

    #[test]
    fn running_away_gives_nothing_and_plays_the_escape_effects() {
        let mut game = new_game();
        walk(&mut game, "road").unwrap();
        finish(&mut game, Outcome::Victory, &[(100, 10)]);
        game.act(GameCommand::Next).unwrap();
        walk(&mut game, "elder");
        game.act(GameCommand::Interact { ambush: false }).unwrap();
        game.act(GameCommand::Next).unwrap();
        game.act(GameCommand::Choose { index: 1 }).unwrap().unwrap();
        let xp = game.save.party[0].xp;

        finish(&mut game, Outcome::Escaped, &[(0, 4)]);

        assert!(game.progress.has(&Flag::new("ran-from-elder")));
        assert_eq!(game.save.party[0].xp, xp, "no experience for running");
        assert_eq!(game.save.party[0].hp, 1, "a fallen hero gets up");
        assert!(game.save.battle.is_none(), "no follow-up battle either");
        assert_eq!(game.scene, Scene::Map);
    }

    /// A game whose slime drops its potion at 100%, `count` at a time, the
    /// potion being of `rarity`.
    fn game_with_potion_drop(rarity: Rarity, count: crate::def::DropCount) -> Game {
        let mut world = (*world()).clone();
        if let Some(potion) = world.items.get_mut(&ItemId::new("potion")) {
            potion.rarity = rarity;
        }
        if let Some(slime) = world.map.monsters.get_mut(&MonsterId::new("slime")) {
            slime.drops[0].count = count;
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        Game::new(world, GameMode::Campaign, Progress::default(), save)
    }

    fn potions(game: &Game) -> u16 {
        game.save
            .inventory
            .get(&ItemId::new("potion"))
            .copied()
            .unwrap_or(0)
    }

    #[test]
    fn each_monster_drops_kalds_within_its_range() {
        let mut world = (*world()).clone();
        if let Some(slime) = world.map.monsters.get_mut(&MonsterId::new("slime")) {
            slime.kalds = crate::def::KaldsRange(5, 9);
        }
        let world = Arc::new(world);
        let save = Save::new(&world, 1);
        let mut game = Game::new(world, GameMode::Campaign, Progress::default(), save);
        walk(&mut game, "road").unwrap();
        let battle = game.save.battle.clone().unwrap();
        let slimes = u32::try_from(battle.monsters.len()).unwrap();
        let before = game.save.kalds;

        game.victory(battle, &after(&[(100, 10)]));

        let gained = game.save.kalds - before;
        assert!((5 * slimes..=9 * slimes).contains(&gained), "{gained}");
    }

    #[test]
    fn a_bounty_carves_its_item_from_each_foe_of_its_race() {
        let mut world = (*world()).clone();
        if let Some(slime) = world.map.monsters.get_mut(&MonsterId::new("slime")) {
            slime.drops.clear();
        }
        let piece = world.map.equipment.keys().next().cloned().unwrap();
        if let Some(def) = world.map.equipment.get_mut(&piece) {
            def.bonus.bounties = vec![crate::def::Bounty {
                race: engine::Race::Amorphous,
                item: ItemId::new("potion"),
                chance: crate::def::Chance::try_from("100%".to_owned()).unwrap(),
            }];
        }
        let world = Arc::new(world);
        let mut save = Save::new(&world, 1);
        let slot = world.map.equipment[&piece].slot;
        save.party[0].gear.insert(slot, piece);
        let mut game = Game::new(world, GameMode::Campaign, Progress::default(), save);
        walk(&mut game, "road").unwrap();
        let battle = game.save.battle.clone().unwrap();
        let before = potions(&game);
        let slimes = u16::try_from(battle.monsters.len()).unwrap();

        game.victory(battle, &after(&[(100, 10)]));

        assert_eq!(potions(&game), before + slimes);
    }

    #[test]
    fn a_drop_comes_in_its_count() {
        let mut game = game_with_potion_drop(Rarity::Common, crate::def::DropCount(2, 2));
        walk(&mut game, "road").unwrap();
        let battle = game.save.battle.clone().unwrap();
        let before = potions(&game);
        let slimes = u16::try_from(battle.monsters.len()).unwrap();

        game.victory(battle, &after(&[(100, 10)]));

        assert_eq!(
            potions(&game),
            before + 2 * slimes,
            "each slime rolls its own"
        );
    }

    #[test]
    fn a_unique_drops_once_per_account_and_never_while_one_is_held() {
        let mut game = game_with_potion_drop(Rarity::Unique, crate::def::DropCount::default());
        walk(&mut game, "road").unwrap();
        let battle = game.save.battle.clone().unwrap();

        // The new game's bag already holds one: none drops.
        game.victory(battle.clone(), &after(&[(100, 10)]));
        assert_eq!(potions(&game), 1);
        assert!(game.progress.uniques.items.is_empty());

        game.save.inventory.clear();
        game.victory(battle.clone(), &after(&[(100, 10)]));
        assert_eq!(potions(&game), 1, "it drops once");

        game.save.inventory.clear();
        game.victory(battle, &after(&[(100, 10)]));
        assert_eq!(potions(&game), 0, "and never again");
    }

    #[test]
    fn engine_battles_can_be_won_and_resolved() {
        let mut game = new_game();
        let order = walk(&mut game, "road").unwrap();

        assert_eq!(fight(&mut game, order), Outcome::Victory);
        assert!(matches!(game.view().scene, SceneView::Victory { .. }));
    }
}
