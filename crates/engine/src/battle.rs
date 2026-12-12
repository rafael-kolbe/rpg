//! The battle loop: ATB gauges, commands, the action queue and the end of the
//! battle. [`Battle::step`] documents the order of a tick.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::action::{ActionCategory, ActionDef, Effect, ItemDef, TargetRule};
use crate::ai::Intent;
use crate::atb::{ATB_FULL, gain_per_tick, speed_percent};
use crate::combatant::{Combatant, TurnState};
use crate::event::{BattleEvent, CancelReason, FailReason, StatusEndReason};
use crate::ids::{ActionId, CombatantId, ItemId, Side};
use crate::record::{PlayerInput, RecordedInput};
use crate::rng::Rng;
use crate::setup::{BattleSetup, CombatantSetup, Opening, SetupError};
use crate::status::{ActiveStatus, COVER_PERCENT, Passive, StatusKind};

/// Who chooses the party's commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyControl {
    /// The player, through [`Battle::submit`].
    Player,
    /// The engine, using each member's `ai` (simulations, auto-battle).
    Ai,
}

/// How a battle ended.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Every enemy was knocked out.
    Victory,
    /// Every party member was knocked out.
    Defeat,
    /// The party ran while an escape was offered ([`Battle::escape`]).
    Escaped,
}

/// A player's choice for a hero's coming turn, given while its gauge
/// charges; it runs when the gauge fills.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Command {
    /// The combatant acting.
    pub actor: CombatantId,
    /// What it does.
    pub kind: CommandKind,
    /// The chosen target, for single-target actions; `None` otherwise.
    #[serde(default)]
    pub target: Option<CombatantId>,
}

/// The battle menu commands.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommandKind {
    /// Basic attack.
    Attack,
    /// A known spell or technic.
    Action {
        /// The action.
        id: ActionId,
    },
    /// Use an item from the inventory.
    Item {
        /// The item.
        id: ItemId,
    },
}

/// Why a command was refused. Nothing changes in the battle when it is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    /// The battle already ended.
    #[error("the battle is over")]
    BattleOver,
    /// No combatant has this id.
    #[error("no combatant {0}")]
    UnknownCombatant(CombatantId),
    /// The engine controls this combatant.
    #[error("{0} is not controlled by the player")]
    NotPlayerControlled(CombatantId),
    /// Knocked out, acting (its gauge is full), or already commanded: a
    /// command must be withdrawn before another is given.
    #[error("{0} cannot take a command now")]
    CannotCommand(CombatantId),
    /// No command to withdraw: none was given, or it already runs.
    #[error("{0} has no command to withdraw")]
    NothingToWithdraw(CombatantId),
    /// The combatant does not know this spell or technic.
    #[error("{actor} does not know `{action}`")]
    UnknownAction {
        /// Who.
        actor: CombatantId,
        /// The action.
        action: ActionId,
    },
    /// Silenced combatants cannot cast spells.
    #[error("{0} is silenced")]
    Silenced(CombatantId),
    /// Exhausted combatants cannot use technics.
    #[error("{0} is exhausted")]
    Exhausted(CombatantId),
    /// Not enough MP for the action.
    #[error("{actor} needs {needed} MP and has {available}")]
    NotEnoughMp {
        /// Who.
        actor: CombatantId,
        /// The action's cost.
        needed: u16,
        /// Current MP.
        available: u16,
    },
    /// The inventory has none of this item.
    #[error("no `{0}` left")]
    OutOfItem(ItemId),
    /// No escape is on offer.
    #[error("no escape on offer")]
    NoEscape,
    /// No line waits to be read.
    #[error("no line to read")]
    NoLine,
    /// A single-target action needs a target.
    #[error("this action needs a target")]
    MissingTarget,
    /// This action does not take a target.
    #[error("this action does not take a target")]
    UnexpectedTarget,
    /// The target is on the wrong side, knocked out (or not, for revival).
    #[error("{0} is not a valid target")]
    InvalidTarget(CombatantId),
}

/// A command turned into a queue entry.
#[derive(Debug, Clone)]
pub(crate) struct QueuedAction {
    pub(crate) actor: CombatantId,
    pub(crate) action: ActionId,
    pub(crate) item: Option<ItemId>,
    pub(crate) target: Option<CombatantId>,
}

/// A battle in progress. [`Battle::step`] documents the order of a tick.
#[derive(Debug, Clone)]
pub struct Battle {
    pub(crate) tick: u32,
    pub(crate) combatants: Vec<Combatant>,
    pub(crate) actions: BTreeMap<ActionId, ActionDef>,
    pub(crate) items: BTreeMap<ItemId, ItemDef>,
    pub(crate) inventory: BTreeMap<ItemId, u16>,
    pub(crate) queue: VecDeque<QueuedAction>,
    pub(crate) rng: Rng,
    pub(crate) outcome: Option<Outcome>,
    pub(crate) opening: Opening,
    /// The player's accepted inputs, for [`Battle::record`].
    pub(crate) inputs: Vec<RecordedInput>,
    /// What [`crate::Effect::Reanimate`] can raise a fallen ally into.
    pub(crate) forms: BTreeMap<String, CombatantSetup>,
    /// An escape on offer right now.
    pub(crate) escape: Option<EscapeWindow>,
    /// An escape was offered and the party stayed (it chose to, or the
    /// offer's time ran out).
    pub(crate) escape_turned_down: bool,
    /// A line said in battle, waiting for the player to read it: time stands
    /// still until [`Battle::continue_after_line`].
    pub(crate) line: Option<SpokenLine>,
    /// Blows landed so far in the action running (a Shadow Bind shares less
    /// with each).
    pub(crate) blow_index: u8,
    /// Who an Aegis spared in the action running: later blows deal 0.
    pub(crate) spared: Vec<CombatantId>,
}

/// A line said in battle ([`crate::setup::FoeLine`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenLine {
    /// Who says it.
    pub speaker: CombatantId,
    /// Fluent message id of the line.
    pub message: String,
}

/// An escape on offer ([`crate::setup::EscapeOffer`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EscapeWindow {
    /// Fluent message id of what is said.
    pub message: String,
    /// Ticks left before it closes: its own clock, which runs with the
    /// battle and also while Wait holds the battle for a command
    /// ([`Battle::wait_tick`]).
    pub ticks_left: u32,
}

impl Battle {
    /// A battle of `combatants` alone, never run: to weigh a blow between
    /// them ([`crate::explain_against`]).
    pub(crate) fn bare(combatants: Vec<Combatant>) -> Self {
        Self {
            tick: 0,
            combatants,
            actions: BTreeMap::new(),
            items: BTreeMap::new(),
            inventory: BTreeMap::new(),
            queue: VecDeque::new(),
            rng: Rng::new(0),
            outcome: None,
            opening: Opening::Normal,
            inputs: Vec::new(),
            forms: BTreeMap::new(),
            escape: None,
            escape_turned_down: false,
            line: None,
            blow_index: 0,
            spared: Vec::new(),
        }
    }

    /// Builds a battle at tick 0.
    ///
    /// # Errors
    ///
    /// [`SetupError`] when the setup breaks a rule: unknown or misplaced
    /// actions, stats out of range, missing AI, malformed AI profiles.
    pub fn new(
        setup: BattleSetup,
        seed: u64,
        party_control: PartyControl,
    ) -> Result<Self, SetupError> {
        setup.validate(party_control)?;
        let BattleSetup {
            encounter,
            actions,
            items,
        } = setup;

        let party = encounter
            .party
            .into_iter()
            .map(|member| (Side::Party, member));
        let enemies = encounter
            .enemies
            .into_iter()
            .map(|member| (Side::Enemies, member));
        let combatants = party
            .chain(enemies)
            .zip(0u8..)
            .map(|((side, member), index)| {
                let player =
                    side == Side::Party && party_control == PartyControl::Player && !member.guest;
                Combatant::new(CombatantId(index), side, member, player)
            })
            .collect();

        let mut battle = Self {
            tick: 0,
            combatants,
            actions,
            items,
            inventory: encounter.inventory,
            queue: VecDeque::new(),
            rng: Rng::new(seed),
            outcome: None,
            opening: encounter.opening,
            inputs: Vec::new(),
            forms: encounter.forms,
            escape: None,
            escape_turned_down: false,
            line: None,
            blow_index: 0,
            spared: Vec::new(),
        };
        battle.start_waits();
        battle.open();
        Ok(battle)
    }

    /// Opening gauges: anywhere up to 90% in a normal battle; in an ambush,
    /// the ambushers start at 60–90% and their victims empty and Distracted.
    /// Then every engine-controlled combatant chooses, so its intent shows
    /// before the player gives the first command.
    fn open(&mut self) {
        let ambushed = match self.opening {
            Opening::Normal => None,
            Opening::PartyAmbush => Some(Side::Enemies),
            Opening::EnemyAmbush => Some(Side::Party),
        };
        let percent = |points: u32| ATB_FULL / 100 * points;
        for index in 0..self.combatants.len() {
            let side = self.combatants[index].side;
            let atb = match ambushed {
                None => self.roll_up_to(percent(90)),
                Some(victims) if side == victims => 0,
                Some(_) => percent(60) + self.roll_up_to(percent(30)),
            };
            let combatant = &mut self.combatants[index];
            combatant.atb = atb;
            if ambushed == Some(side) {
                combatant
                    .statuses
                    .push(ActiveStatus::new(StatusKind::Distracted, None));
            }
        }
        for index in 0..self.combatants.len() {
            if !self.combatants[index].player_controlled {
                self.refresh_intent(self.combatants[index].id);
            }
        }
    }

    /// A random value in `0..=max`.
    fn roll_up_to(&mut self, max: u32) -> u32 {
        u32::try_from(self.rng.below(u64::from(max) + 1)).unwrap_or(0)
    }

    /// Ticks elapsed (100 ms each).
    #[must_use]
    pub fn tick(&self) -> u32 {
        self.tick
    }

    /// How the battle opened: normally or with an ambush.
    #[must_use]
    pub fn opening(&self) -> Opening {
        self.opening
    }

    /// How the battle ended, once it has.
    #[must_use]
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Every combatant: party first, then enemies.
    #[must_use]
    pub fn combatants(&self) -> &[Combatant] {
        &self.combatants
    }

    /// One combatant.
    #[must_use]
    pub fn combatant(&self, id: CombatantId) -> Option<&Combatant> {
        self.combatants.get(usize::from(id.0))
    }

    /// Definition of an action.
    #[must_use]
    pub fn action(&self, id: &ActionId) -> Option<&ActionDef> {
        self.actions.get(id)
    }

    /// The definition `actor` uses for an action: its own version (a hero's
    /// skill at its level and traits), else the shared one.
    #[must_use]
    pub fn def_of(&self, actor: CombatantId, id: &ActionId) -> Option<&ActionDef> {
        self.combatant(actor)
            .and_then(|c| c.skills.get(id))
            .or_else(|| self.actions.get(id))
    }

    /// Definition of an item.
    #[must_use]
    pub fn item(&self, id: &ItemId) -> Option<&ItemDef> {
        self.items.get(id)
    }

    /// Positions, among the enemies, of those that fled (a thief with its
    /// loot): they give no reward.
    #[must_use]
    pub fn fled_enemies(&self) -> Vec<usize> {
        self.combatants
            .iter()
            .filter(|c| c.side == Side::Enemies)
            .enumerate()
            .filter(|(_, c)| c.has_fled())
            .map(|(index, _)| index)
            .collect()
    }

    /// Items left, by id (items reserved by queued actions excluded).
    #[must_use]
    pub fn inventory(&self) -> &BTreeMap<ItemId, u16> {
        &self.inventory
    }

    /// Heroes the player commands that have no command for their coming
    /// turn (standing, gauge charging).
    pub fn awaiting_command(&self) -> impl Iterator<Item = CombatantId> + '_ {
        self.combatants
            .iter()
            .filter(|c| Self::commandable(c) && c.intent.is_none())
            .map(|c| c.id)
    }

    /// Whether time must stop for the player's first commands: after the
    /// party ambushes, until every hero has one.
    #[must_use]
    pub fn holds_for_ambush(&self) -> bool {
        self.opening == Opening::PartyAmbush
            && self.tick == 0
            && self.awaiting_command().next().is_some()
    }

    fn commandable(combatant: &Combatant) -> bool {
        // Out of time: frozen mid-move, its command stays as it was.
        combatant.player_controlled
            && !combatant.is_out()
            && combatant.state == TurnState::Charging
            && !combatant.has_status(StatusKind::Timeless)
    }

    /// Gives a hero the command for its coming turn, any time while its
    /// gauge charges; it runs when the gauge fills. An item is reserved at
    /// once.
    ///
    /// # Errors
    ///
    /// [`CommandError`] when the command is not allowed right now; the battle
    /// is left untouched.
    pub fn submit(&mut self, command: &Command) -> Result<Vec<BattleEvent>, CommandError> {
        let actor = self.commanded(command.actor)?;
        if actor.intent.is_some() {
            return Err(CommandError::CannotCommand(command.actor));
        }

        let (action, item) = self.validate(command.actor, &command.kind, command.target)?;
        self.reserve(command.actor, item.as_ref());
        self.combatant_mut(command.actor).intent = Some(Intent {
            kind: command.kind.clone(),
            target: command.target,
        });
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::Command {
                command: command.clone(),
            },
        });
        Ok(vec![BattleEvent::CommandChosen {
            actor: command.actor,
            action,
            item,
        }])
    }

    /// Runs from the battle while an escape is on offer: it ends at once,
    /// [`Outcome::Escaped`].
    ///
    /// # Errors
    ///
    /// [`CommandError::BattleOver`] after the end, [`CommandError::NoEscape`]
    /// when no escape is on offer.
    pub fn escape(&mut self) -> Result<Vec<BattleEvent>, CommandError> {
        if self.outcome.is_some() {
            return Err(CommandError::BattleOver);
        }
        if self.escape.take().is_none() {
            return Err(CommandError::NoEscape);
        }
        self.outcome = Some(Outcome::Escaped);
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::Escape,
        });
        Ok(vec![BattleEvent::BattleEnded {
            outcome: Outcome::Escaped,
        }])
    }

    /// Lets the battle go on after the player read a line said in it.
    ///
    /// # Errors
    ///
    /// [`CommandError::NoLine`] when no line waits.
    pub fn continue_after_line(&mut self) -> Result<Vec<BattleEvent>, CommandError> {
        if self.line.take().is_none() {
            return Err(CommandError::NoLine);
        }
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::ContinueAfterLine,
        });
        Ok(Vec::new())
    }

    /// The line waiting to be read, if any.
    #[must_use]
    pub fn line(&self) -> Option<&SpokenLine> {
        self.line.as_ref()
    }

    /// A foe's line for `trigger` is said, once, if its speaker stands in
    /// the battle. It stops time only when the player commands the party
    /// (the engine playing both sides never waits).
    pub(crate) fn say_line(
        &mut self,
        foe: CombatantId,
        trigger: crate::setup::LineTrigger,
        events: &mut Vec<BattleEvent>,
    ) {
        let foe_index = usize::from(foe.0);
        let Some(position) = self.combatants[foe_index].lines.iter().position(|line| {
            line.when == trigger
                && self
                    .combatants
                    .iter()
                    .any(|c| c.name == line.speaker && !c.is_out())
        }) else {
            return;
        };
        let line = self.combatants[foe_index].lines.remove(position);
        let Some(speaker) = self
            .combatants
            .iter()
            .find(|c| c.name == line.speaker && !c.is_out())
            .map(|c| c.id)
        else {
            return;
        };
        events.push(BattleEvent::LineSaid {
            speaker,
            message: line.message.clone(),
        });
        if self.combatants.iter().any(|c| c.player_controlled) {
            self.line = Some(SpokenLine {
                speaker,
                message: line.message,
            });
        }
    }

    /// One tick of an escape's own clock while the battle itself stands
    /// still (Wait holding it for a command): the offer's seconds run
    /// whatever the party does. Recorded, so a replay closes it at the same
    /// moment. Nothing happens without an offer.
    pub fn wait_tick(&mut self) -> Vec<BattleEvent> {
        let mut events = Vec::new();
        if self.outcome.is_some() || self.escape.is_none() {
            return events;
        }
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::WaitTick,
        });
        self.run_escape_clock(&mut events);
        events
    }

    /// Counts a tick down on the escape's clock; at zero the offer closes.
    fn run_escape_clock(&mut self, events: &mut Vec<BattleEvent>) {
        let Some(window) = self.escape.as_mut() else {
            return;
        };
        window.ticks_left = window.ticks_left.saturating_sub(1);
        if window.ticks_left == 0 {
            self.close_escape(events);
        }
    }

    fn close_escape(&mut self, events: &mut Vec<BattleEvent>) {
        self.escape = None;
        self.escape_turned_down = true;
        events.push(BattleEvent::EscapeClosed);
    }

    /// Turns an escape on offer down: the party stays and fights on, and
    /// the offer closes at once.
    ///
    /// # Errors
    ///
    /// [`CommandError::BattleOver`] after the end, [`CommandError::NoEscape`]
    /// when no escape is on offer.
    pub fn stay(&mut self) -> Result<Vec<BattleEvent>, CommandError> {
        if self.outcome.is_some() {
            return Err(CommandError::BattleOver);
        }
        if self.escape.is_none() {
            return Err(CommandError::NoEscape);
        }
        let mut events = Vec::new();
        self.close_escape(&mut events);
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::Stay,
        });
        Ok(events)
    }

    /// The escape on offer, if any.
    #[must_use]
    pub fn escape_window(&self) -> Option<&EscapeWindow> {
        self.escape.as_ref()
    }

    /// Opens a foe's escape offer once its HP falls to the offer's share.
    pub(crate) fn offer_escape(&mut self, foe: CombatantId, events: &mut Vec<BattleEvent>) {
        let combatant = &mut self.combatants[usize::from(foe.0)];
        let due = combatant
            .escape_offer
            .as_ref()
            .is_some_and(|offer| combatant.hp_percent() <= u16::from(offer.at_hp_percent));
        if !due || combatant.is_out() {
            return;
        }
        let Some(offer) = combatant.escape_offer.take() else {
            return;
        };
        self.escape = Some(EscapeWindow {
            message: offer.message.clone(),
            ticks_left: u32::from(offer.seconds) * 1000 / crate::atb::TICK_MS,
        });
        events.push(BattleEvent::EscapeOffered {
            message: offer.message,
            seconds: offer.seconds,
        });
    }

    /// Takes back a hero's command before its gauge fills. The gauge starts
    /// over and a reserved item returns to the bag.
    ///
    /// # Errors
    ///
    /// [`CommandError`] when the hero has no command waiting; the battle is
    /// left untouched.
    pub fn withdraw(&mut self, actor: CombatantId) -> Result<Vec<BattleEvent>, CommandError> {
        let waiting = match self.commanded(actor) {
            Ok(hero) => hero.intent.is_some(),
            Err(CommandError::CannotCommand(_)) => false,
            Err(error) => return Err(error),
        };
        if !waiting {
            return Err(CommandError::NothingToWithdraw(actor));
        }
        let mut events = Vec::new();
        self.drop_command(actor, CancelReason::Withdrawn, &mut events);
        self.combatant_mut(actor).reset_turn();
        self.inputs.push(RecordedInput {
            tick: self.tick,
            input: PlayerInput::Withdraw { actor },
        });
        Ok(events)
    }

    /// The hero a player input is for, if the player may command it now.
    fn commanded(&self, id: CombatantId) -> Result<&Combatant, CommandError> {
        if self.outcome.is_some() {
            return Err(CommandError::BattleOver);
        }
        let actor = self
            .combatant(id)
            .ok_or(CommandError::UnknownCombatant(id))?;
        if !actor.player_controlled {
            return Err(CommandError::NotPlayerControlled(id));
        }
        if !Self::commandable(actor) {
            return Err(CommandError::CannotCommand(id));
        }
        Ok(actor)
    }

    /// Drops a hero's chosen command (withdrawn, knocked out), returning its
    /// reserved item. Engine-controlled combatants reserve nothing before
    /// acting: their intent is just forgotten.
    fn drop_command(
        &mut self,
        id: CombatantId,
        reason: CancelReason,
        events: &mut Vec<BattleEvent>,
    ) {
        let combatant = self.combatant_mut(id);
        let player = combatant.player_controlled;
        let Some(intent) = combatant.intent.take() else {
            return;
        };
        if !player {
            return;
        }
        let (action, item) = self.action_of(id, &intent.kind);
        self.cancel(id, action, item, reason, events);
    }

    /// The action a command runs and the item it uses, without checking
    /// stock (the item of a chosen command is already reserved).
    pub(crate) fn action_of(
        &self,
        actor: CombatantId,
        kind: &CommandKind,
    ) -> (ActionId, Option<ItemId>) {
        match kind {
            CommandKind::Attack => (self.combatants[usize::from(actor.0)].attack.clone(), None),
            CommandKind::Action { id } => (id.clone(), None),
            CommandKind::Item { id } => (self.items[id].action.clone(), Some(id.clone())),
        }
    }

    fn reserve(&mut self, actor: CombatantId, item: Option<&ItemId>) {
        if let Some(item) = item
            && let Some(count) = self.bag_mut(actor).get_mut(item)
        {
            *count -= 1;
        }
    }

    /// Advances the battle by one tick (100 ms), in a fixed order:
    /// 1. status timers and Poison/Regen pulses;
    /// 2. ATB gauges fill; the AI keeps its intent for the coming turn
    ///    current while charging; a full gauge sends the combatant's command
    ///    to the action queue (a hero with none attacks a random enemy);
    /// 3. the action queue runs: every action queued resolves at once, in
    ///    the order the gauges filled (an action of someone out of time
    ///    waits);
    /// 4. the battle ends when one side has no combatant standing.
    ///
    /// Does nothing once the battle is over.
    pub fn step(&mut self) -> Vec<BattleEvent> {
        let mut events = Vec::new();
        if self.outcome.is_some() || self.line.is_some() {
            return events;
        }
        self.tick += 1;
        self.run_escape_clock(&mut events);

        self.tick_statuses(&mut events);
        if self.settle(&mut events) {
            return events;
        }
        self.fill_gauges(&mut events);
        self.run_queue(&mut events);
        self.settle(&mut events);
        events
    }

    /// Validates an engine-controlled combatant's command, reserves its item
    /// and queues it.
    fn perform(
        &mut self,
        actor: CombatantId,
        kind: &CommandKind,
        target: Option<CombatantId>,
        events: &mut Vec<BattleEvent>,
    ) -> Result<(), CommandError> {
        let (action, item) = self.validate(actor, kind, target)?;
        self.reserve(actor, item.as_ref());
        self.enqueue(
            QueuedAction {
                actor,
                action,
                item,
                target,
            },
            events,
        );
        Ok(())
    }

    fn enqueue(&mut self, queued: QueuedAction, events: &mut Vec<BattleEvent>) {
        self.combatant_mut(queued.actor).state = TurnState::Queued;
        events.push(BattleEvent::ActionQueued {
            actor: queued.actor,
            action: queued.action.clone(),
            item: queued.item.clone(),
        });
        self.queue.push_back(queued);
    }

    /// Whether the command would be accepted right now.
    pub(crate) fn can_perform(
        &self,
        actor: CombatantId,
        kind: &CommandKind,
        target: Option<CombatantId>,
    ) -> bool {
        self.validate(actor, kind, target).is_ok()
    }

    /// Every check of a queued command: known action, item in stock, MP,
    /// Silence, Exhaust and target. Returns the action and the item it consumes.
    fn validate(
        &self,
        actor: CombatantId,
        kind: &CommandKind,
        target: Option<CombatantId>,
    ) -> Result<(ActionId, Option<ItemId>), CommandError> {
        let (action, item) = self.resolve_command(actor, kind)?;
        let def = self
            .def_of(actor, &action)
            .ok_or_else(|| CommandError::UnknownAction {
                actor,
                action: action.clone(),
            })?;
        self.check_usable(actor, def)?;
        self.check_target(actor, def, target)?;
        Ok((action, item))
    }

    /// The action a command runs, and the item it consumes.
    pub(crate) fn resolve_command(
        &self,
        actor: CombatantId,
        kind: &CommandKind,
    ) -> Result<(ActionId, Option<ItemId>), CommandError> {
        let combatant = &self.combatants[usize::from(actor.0)];
        match kind {
            CommandKind::Attack => Ok((combatant.attack.clone(), None)),
            CommandKind::Action { id } => {
                if combatant.actions.contains(id) {
                    Ok((id.clone(), None))
                } else {
                    Err(CommandError::UnknownAction {
                        actor,
                        action: id.clone(),
                    })
                }
            }
            CommandKind::Item { id } => {
                let in_stock = self.bag(actor).get(id).copied().unwrap_or(0) > 0;
                match self.items.get(id) {
                    Some(item) if in_stock => Ok((item.action.clone(), Some(id.clone()))),
                    _ => Err(CommandError::OutOfItem(id.clone())),
                }
            }
        }
    }

    /// Silence, Exhaust and MP checks.
    pub(crate) fn check_usable(
        &self,
        actor: CombatantId,
        def: &ActionDef,
    ) -> Result<(), CommandError> {
        let combatant = &self.combatants[usize::from(actor.0)];
        if def.category == ActionCategory::Magic && combatant.has_status(StatusKind::Silence) {
            return Err(CommandError::Silenced(actor));
        }
        if def.category == ActionCategory::Technic && combatant.has_status(StatusKind::Exhaust) {
            return Err(CommandError::Exhausted(actor));
        }
        let needed = self.mp_cost_of(actor, def);
        if combatant.mp < needed {
            return Err(CommandError::NotEnoughMp {
                actor,
                needed,
                available: combatant.mp,
            });
        }
        Ok(())
    }

    fn check_target(
        &self,
        actor: CombatantId,
        def: &ActionDef,
        target: Option<CombatantId>,
    ) -> Result<(), CommandError> {
        match (def.target.needs_target(), target) {
            (true, None) => Err(CommandError::MissingTarget),
            (false, Some(_)) => Err(CommandError::UnexpectedTarget),
            (false, None) => Ok(()),
            (true, Some(target)) => {
                if self.is_eligible(actor, def, target) {
                    Ok(())
                } else {
                    Err(CommandError::InvalidTarget(target))
                }
            }
        }
    }

    /// MP `def` costs `actor` right now: once, or once per target it would
    /// reach.
    pub(crate) fn mp_cost_of(&self, actor: CombatantId, def: &ActionDef) -> u16 {
        if !def.mp_per_target {
            return self.thrifty(actor, def.mp_cost);
        }
        let reached = self
            .combatants
            .iter()
            .filter(|c| self.is_eligible(actor, def, c.id))
            .count();
        let reached = match def.target {
            TargetRule::AllEnemies | TargetRule::AllAllies => reached,
            _ => reached.min(1),
        };
        self.thrifty(
            actor,
            def.mp_cost
                .saturating_mul(u16::try_from(reached).unwrap_or(u16::MAX)),
        )
    }

    /// `cost` after the actor's Thrift (gear that saves MP), at least 1 when
    /// it was more than 0.
    fn thrifty(&self, actor: CombatantId, cost: u16) -> u16 {
        let off = self.combatant(actor).map_or(0, |c| {
            c.passive_sum(|p| match p {
                Passive::Thrift { percent } => Some(*percent),
                _ => None,
            })
        });
        if cost == 0 || off == 0 {
            return cost;
        }
        let kept = u32::from(cost) * u32::from(100 - off.min(90)) / 100;
        u16::try_from(kept.max(1)).unwrap_or(cost)
    }

    /// `cost` after the actor's Channel: a chance to pay half (rounded
    /// up). It halves what is paid, never what is needed to start.
    fn channeled(&mut self, actor: CombatantId, cost: u16) -> u16 {
        let chance = self.combatant(actor).map_or(0, |c| {
            c.passive_sum(|p| match p {
                Passive::Channel { percent } => Some(*percent),
                _ => None,
            })
        });
        if chance > 0
            && self
                .rng
                .chance_percent(u8::try_from(chance.min(100)).unwrap_or(100))
        {
            cost.div_ceil(2)
        } else {
            cost
        }
    }

    /// Whether `target` can receive `def` from `actor` right now.
    pub(crate) fn is_eligible(
        &self,
        actor: CombatantId,
        def: &ActionDef,
        target: CombatantId,
    ) -> bool {
        let Some(target) = self.combatant(target) else {
            return false;
        };
        let actor_side = self.combatants[usize::from(actor.0)].side;
        let side = if def.target.on_own_side() {
            actor_side
        } else {
            actor_side.opponent()
        };
        target.side == side
            && !target.has_fled()
            && target.is_knocked_out() == def.effect.targets_knocked_out()
            && !(def.effect == Effect::Devour && target.id == actor)
            && !(def.target == TargetRule::OtherAlly && target.id == actor)
            && !(def.melee && target.has_status(StatusKind::Flight))
            && match def.effect {
                Effect::Summon { up_to, .. } => self.summon_place(actor, up_to).is_some(),
                _ => true,
            }
    }

    /// Final targets of an action about to execute. A single target that is
    /// no longer eligible is replaced by a random eligible one on the same side.
    pub(crate) fn resolve_targets(
        &mut self,
        actor: CombatantId,
        def: &ActionDef,
        requested: Option<CombatantId>,
    ) -> Vec<CombatantId> {
        let eligible: Vec<CombatantId> = self
            .combatants
            .iter()
            .map(|c| c.id)
            .filter(|&id| self.is_eligible(actor, def, id))
            .collect();

        match def.target {
            TargetRule::AllEnemies | TargetRule::AllAllies => eligible,
            TargetRule::RandomEnemies => {
                let mut pool = eligible;
                let mut drawn = Vec::new();
                for _ in 0..def.hits {
                    let Some(id) = self.rng.pick(&pool) else {
                        break;
                    };
                    pool.retain(|&other| other != id);
                    drawn.push(id);
                }
                drawn
            }
            TargetRule::User => eligible.into_iter().filter(|&id| id == actor).collect(),
            TargetRule::SingleEnemy | TargetRule::SingleAlly | TargetRule::OtherAlly => {
                // Provoked: only the provoker, while it can be reached.
                let provoker = self.combatants[usize::from(actor.0)]
                    .status(StatusKind::Provoked)
                    .and_then(|s| s.by)
                    .filter(|by| def.target == TargetRule::SingleEnemy && eligible.contains(by));
                let chosen = match (provoker, requested) {
                    (Some(by), _) => Some(by),
                    (None, Some(id)) if eligible.contains(&id) => Some(id),
                    // A creature is devoured or raised by choice, never a stand-in.
                    _ if matches!(def.effect, Effect::Devour | Effect::Reanimate { .. }) => None,
                    _ => self.rng.pick(&eligible),
                };
                let Some(chosen) = chosen else {
                    return Vec::new();
                };
                let mut targets = vec![chosen];
                targets.extend(self.extra_targets(chosen, def, &eligible));
                targets
            }
        }
    }

    /// The targets beside the chosen one a skill's `+1 target` levels add:
    /// its neighbors in the line, or others at random.
    fn extra_targets(
        &mut self,
        chosen: CombatantId,
        def: &ActionDef,
        eligible: &[CombatantId],
    ) -> Vec<CombatantId> {
        let mut others: Vec<CombatantId> = eligible
            .iter()
            .copied()
            .filter(|&id| id != chosen)
            .collect();
        let wanted = usize::from(def.shape.extra_targets);
        match def.shape.spread {
            crate::action::Spread::Neighbors => {
                others.sort_by_key(|id| (id.0.abs_diff(chosen.0), id.0));
                others.truncate(wanted);
                others
            }
            crate::action::Spread::Random => {
                let mut drawn = Vec::new();
                while drawn.len() < wanted {
                    let Some(id) = self.rng.pick(&others) else {
                        break;
                    };
                    others.retain(|&other| other != id);
                    drawn.push(id);
                }
                drawn
            }
        }
    }

    fn fill_gauges(&mut self, events: &mut Vec<BattleEvent>) {
        for index in 0..self.combatants.len() {
            let combatant = &self.combatants[index];
            if combatant.is_out()
                || combatant.state != TurnState::Charging
                || combatant.has_status(StatusKind::Timeless)
            {
                continue;
            }
            if !combatant.player_controlled {
                self.refresh_intent(combatant.id);
            }
            let combatant = &mut self.combatants[index];

            let speed = speed_percent(|status| match status {
                StatusKind::Haste => combatant.hasted(),
                _ => combatant.has_status(status),
            });
            let reload = u32::from(combatant.potency(StatusKind::QuickReload));
            let forlorn = u32::from(combatant.passive_sum(|p| match p {
                Passive::Forlorn { percent } => Some(*percent),
                _ => None,
            }))
            .min(100);
            let side = combatant.side;
            let id = combatant.id;
            let alone = forlorn > 0
                && !self
                    .combatants
                    .iter()
                    .any(|c| c.side == side && c.id != id && !c.is_out());
            let combatant = &mut self.combatants[index];
            let mut gain =
                gain_per_tick(combatant.stats.attributes.agility, speed) * (100 + reload) / 100;
            if alone {
                gain = gain * (100 - forlorn) / 100;
            }
            gain = gain * (100 - u32::from(combatant.winded)) / 100;
            combatant.atb = (combatant.atb + gain).min(ATB_FULL);
            if combatant.atb < ATB_FULL {
                continue;
            }

            let id = combatant.id;
            combatant.winded = 0;
            self.spend_impetus_charge(id, events);
            let combatant = &mut self.combatants[index];
            if combatant.remove_status(StatusKind::Distracted) {
                events.push(BattleEvent::StatusRemoved {
                    target: id,
                    status: StatusKind::Distracted,
                    reason: StatusEndReason::GaugeFull,
                });
            }
            let player_controlled = combatant.player_controlled;
            let intent = combatant.intent.take();
            match intent {
                // A hero's command was checked and its item reserved when
                // given; whatever changed since is settled when it runs.
                Some(intent) if player_controlled => {
                    let (action, item) = self.action_of(id, &intent.kind);
                    self.enqueue(
                        QueuedAction {
                            actor: id,
                            action,
                            item,
                            target: intent.target,
                        },
                        events,
                    );
                }
                Some(intent) => {
                    if self
                        .perform(id, &intent.kind, intent.target, events)
                        .is_err()
                    {
                        self.attack_at_random(id, events);
                    }
                }
                // Nothing chosen in time: the basic attack on anyone.
                None => self.attack_at_random(id, events),
            }
        }
    }

    /// The basic attack on a random enemy. Should no target be left, the
    /// turn passes.
    fn attack_at_random(&mut self, id: CombatantId, events: &mut Vec<BattleEvent>) {
        let (kind, target) = self.basic_attack(id);
        if self.perform(id, &kind, target, events).is_err() {
            self.combatant_mut(id).reset_turn();
        }
    }

    fn run_queue(&mut self, events: &mut Vec<BattleEvent>) {
        while !self.side_defeated() {
            // An action of someone out of time waits where it is.
            let next = self.queue.iter().position(|queued| {
                !self.combatants[usize::from(queued.actor.0)].has_status(StatusKind::Timeless)
            });
            let Some(queued) = next.and_then(|index| self.queue.remove(index)) else {
                break;
            };
            self.execute(queued, events);
        }
    }

    fn execute(&mut self, queued: QueuedAction, events: &mut Vec<BattleEvent>) {
        let QueuedAction {
            actor,
            action,
            item,
            target,
        } = queued;
        let Some(def) = self.def_of(actor, &action).cloned() else {
            return;
        };

        if self
            .combatant(actor)
            .is_some_and(|c| c.has_status(StatusKind::Sleep))
        {
            self.cancel(actor, action, item, CancelReason::ActorAsleep, events);
            return;
        }

        let failure = match self.check_usable(actor, &def) {
            Err(CommandError::Silenced(_)) => Some(FailReason::Silenced),
            Err(CommandError::Exhausted(_)) => Some(FailReason::Exhausted),
            Err(_) => Some(FailReason::NotEnoughMp),
            Ok(()) => None,
        };
        let failure = failure.or_else(|| {
            let combatant = &self.combatants[usize::from(actor.0)];
            let chance_bp = combatant
                .has_status(StatusKind::Paralyze)
                .then(|| crate::damage::paralysis_fail_bp(combatant.stats.attributes.vitality))?;
            (self.rng.below(10_000) < chance_bp).then_some(FailReason::Paralyzed)
        });
        let mut targets = if failure.is_none() {
            self.resolve_targets(actor, &def, target)
        } else {
            Vec::new()
        };
        let provoked = self.combatants[usize::from(actor.0)].has_status(StatusKind::Provoked);
        if def.target == TargetRule::SingleEnemy
            && !provoked
            && let [protected] = targets[..]
            && let Some(protector) = self.protector_of(protected)
            && self.rng.chance_percent(self.cover_chance(protector))
        {
            targets = vec![protector];
            events.push(BattleEvent::Covered {
                protector,
                protected,
            });
        }
        let failure = failure.or_else(|| targets.is_empty().then_some(FailReason::NoValidTarget));

        let combatant = self.combatant_mut(actor);
        combatant.reset_turn();

        if let Some(reason) = failure {
            self.refund(actor, item.as_ref());
            events.push(BattleEvent::ActionFailed {
                actor,
                action,
                item,
                reason,
            });
            return;
        }

        let mp_spent = self.thrifty(
            actor,
            if def.mp_per_target {
                def.mp_cost
                    .saturating_mul(u16::try_from(targets.len()).unwrap_or(u16::MAX))
            } else {
                def.mp_cost
            },
        );
        let mp_spent = self.channeled(actor, mp_spent);
        let combatant = self.combatant_mut(actor);
        combatant.mp = combatant.mp.saturating_sub(mp_spent);
        self.count_action(actor, &action);
        events.push(BattleEvent::ActionStarted {
            actor,
            action,
            item,
            targets: targets.clone(),
            mp_spent,
        });
        self.deliver(actor, &def, targets, events);
        self.misfortune(actor, events);
    }

    /// After `actor`'s action, each Misfortune it wears rolls to put its
    /// status on it.
    fn misfortune(&mut self, actor: CombatantId, events: &mut Vec<BattleEvent>) {
        let rolls: Vec<(StatusKind, u8, u16)> = self.combatants[usize::from(actor.0)]
            .passives
            .iter()
            .filter_map(|p| match p {
                Passive::Misfortune {
                    status,
                    percent,
                    duration_ticks,
                } => Some((*status, *percent, *duration_ticks)),
                _ => None,
            })
            .collect();
        for (status, percent, ticks) in rolls {
            let standing = self.combatant(actor).is_some_and(|c| !c.is_out());
            if standing && self.rng.chance_percent(percent) {
                self.apply_status(actor, status, Some(ticks), events);
            }
        }
    }

    /// An action reaching its targets: every blow on each, then a spell's
    /// echo, then the gauge it leaves its user with.
    fn deliver(
        &mut self,
        actor: CombatantId,
        def: &ActionDef,
        targets: Vec<CombatantId>,
        events: &mut Vec<BattleEvent>,
    ) {
        let delivery = crate::effects::Delivery::of(
            def,
            &self.combatants[usize::from(actor.0)].stats.attributes,
        );
        let aimed = targets.first().copied();
        let reached = targets.len();
        self.blow_index = 0;
        self.spared.clear();
        // A random-target action already drew one target per blow; any other
        // gives each of its targets every blow.
        let blows = if def.target == TargetRule::RandomEnemies {
            1
        } else {
            def.hits.max(1)
        };
        for target in targets {
            for _ in 0..blows {
                if self
                    .combatant(target)
                    .is_some_and(|c| c.is_out() != def.effect.targets_knocked_out())
                {
                    break;
                }
                self.land(actor, target, def, delivery, events);
            }
        }
        if let Some(aimed) = aimed
            && def.category == ActionCategory::Magic
            && def.effect.echoes()
        {
            self.echo(actor, def, aimed, reached, delivery, events);
        }
        if def.shape.slow_after > 0 {
            self.combatant_mut(actor).winded = def.shape.slow_after.min(99);
        }
        if def.shape.gauge_after > 0 {
            let combatant = self.combatant_mut(actor);
            if !combatant.is_out() {
                combatant.atb = ATB_FULL * u32::from(def.shape.gauge_after.min(99)) / 100;
            }
        }
        self.rethink_gambits();
    }

    /// An action changed the field: a guest chooses again on its next
    /// tick, so a blow that leaves an ally low is answered at once, as the
    /// player would answer it. A monster keeps the intent it announced.
    fn rethink_gambits(&mut self) {
        for combatant in &mut self.combatants {
            if combatant.guest {
                combatant.intent = None;
            }
        }
    }

    fn cancel(
        &mut self,
        actor: CombatantId,
        action: ActionId,
        item: Option<ItemId>,
        reason: CancelReason,
        events: &mut Vec<BattleEvent>,
    ) {
        self.refund(actor, item.as_ref());
        events.push(BattleEvent::ActionCancelled {
            actor,
            action,
            item,
            reason,
        });
    }

    fn refund(&mut self, actor: CombatantId, item: Option<&ItemId>) {
        if let Some(item) = item {
            *self.bag_mut(actor).entry(item.clone()).or_insert(0) += 1;
        }
    }

    /// Where `actor` takes its items from: the party's bag, or its own items
    /// (a monster's, or a guest's, filled anew for each battle).
    pub(crate) fn bag(&self, actor: CombatantId) -> &BTreeMap<ItemId, u16> {
        self.combatants[usize::from(actor.0)]
            .items
            .as_ref()
            .unwrap_or(&self.inventory)
    }

    fn bag_mut(&mut self, actor: CombatantId) -> &mut BTreeMap<ItemId, u16> {
        match self.combatants[usize::from(actor.0)].items.as_mut() {
            Some(own) => own,
            None => &mut self.inventory,
        }
    }

    /// Drops every queued action of `actor` (knocked out or asleep).
    pub(crate) fn cancel_queued(
        &mut self,
        actor: CombatantId,
        reason: CancelReason,
        events: &mut Vec<BattleEvent>,
    ) {
        let (dropped, kept): (Vec<_>, Vec<_>) = self
            .queue
            .drain(..)
            .partition(|queued| queued.actor == actor);
        self.queue = kept.into();
        for queued in dropped {
            self.cancel(queued.actor, queued.action, queued.item, reason, events);
        }
    }

    /// `id` leaves the battle for good, with whatever it stole.
    pub(crate) fn flee(&mut self, id: CombatantId, events: &mut Vec<BattleEvent>) {
        let combatant = self.combatant_mut(id);
        combatant.reset_turn();
        combatant.state = TurnState::Fled;
        combatant.intent = None;
        let gone = std::mem::take(&mut combatant.statuses);
        for status in &gone {
            self.unapply(id, status);
        }
        events.push(BattleEvent::Fled { combatant: id });
    }

    pub(crate) fn knock_out(&mut self, id: CombatantId, events: &mut Vec<BattleEvent>) {
        self.pass_disease(id, events);
        // What the other side learned about it outlives the knockout, and so
        // do a spent spirit and a stopped clock; what the rest gave is taken
        // back.
        let lasting = |kind: StatusKind| {
            matches!(
                kind,
                StatusKind::Analyzed | StatusKind::Timeless | StatusKind::Death
            )
        };
        let gone: Vec<_> = self.combatants[usize::from(id.0)]
            .statuses
            .iter()
            .filter(|s| !lasting(s.kind))
            .copied()
            .collect();
        for status in &gone {
            self.unapply(id, status);
        }
        let combatant = self.combatant_mut(id);
        combatant.hp = 0;
        combatant.statuses.retain(|status| lasting(status.kind));
        combatant.reset_turn();
        let dropped = std::mem::take(&mut combatant.stolen);
        events.push(BattleEvent::KnockedOut { combatant: id });
        for item in dropped {
            *self.inventory.entry(item.clone()).or_insert(0) += 1;
            events.push(BattleEvent::Recovered {
                combatant: id,
                item,
            });
        }
        self.cancel_queued(id, CancelReason::ActorKnockedOut, events);
        self.drop_command(id, CancelReason::ActorKnockedOut, events);
        self.react_to_fall(id);
        self.frenzy_on_fall(id, events);
        // What it called stands only while it does.
        let called: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| c.summoner == Some(id) && !c.is_out())
            .map(|c| c.id)
            .collect();
        for summon in called {
            self.knock_out(summon, events);
        }
    }

    /// An ally fell: each standing one of its side with a Frenzy
    /// ([`Passive::Frenzy`]) takes a stack (10 at most).
    fn frenzy_on_fall(&mut self, fallen: CombatantId, events: &mut Vec<BattleEvent>) {
        let side = self.combatants[usize::from(fallen.0)].side;
        let frenzied: Vec<(CombatantId, u16)> = self
            .combatants
            .iter()
            .filter(|c| c.side == side && c.id != fallen && !c.is_out())
            .filter_map(|c| {
                let percent = c.passive_sum(|p| match p {
                    Passive::Frenzy { percent } => Some(*percent),
                    _ => None,
                });
                (percent > 0).then_some((c.id, percent))
            })
            .collect();
        for (id, percent) in frenzied {
            let placement = crate::conditions::Placement {
                potency: percent,
                ..crate::conditions::Placement::plain(StatusKind::Frenzy, None)
            };
            self.place_status(id, placement, false, events);
        }
    }

    /// The chance `protector`'s Cover takes a hit: its own (a Paladin's
    /// skill level), or the usual 70%.
    fn cover_chance(&self, protector: CombatantId) -> u8 {
        let potency = self.combatants[usize::from(protector.0)].potency(StatusKind::Cover);
        if potency == 0 {
            COVER_PERCENT
        } else {
            u8::try_from(potency.min(100)).unwrap_or(100)
        }
    }

    /// A standing ally of `protected` whose Cover can take a hit for it.
    fn protector_of(&self, protected: CombatantId) -> Option<CombatantId> {
        let side = self.combatant(protected)?.side;
        self.combatants
            .iter()
            .find(|c| {
                c.side == side
                    && c.id != protected
                    && !c.is_out()
                    && c.has_status(StatusKind::Cover)
                    && !c.has_status(StatusKind::Sleep)
            })
            .map(|c| c.id)
    }

    /// Whether a side can no longer fight: everyone is down, or, for a side
    /// with leaders, every leader is.
    /// Whether `side` can no longer fight: every member (every leader, if
    /// it has any) knocked out or out of time.
    fn side_out(&self, side: Side) -> bool {
        let members = || self.combatants.iter().filter(move |c| c.side == side);
        let done = |c: &Combatant| c.is_out() || c.has_status(StatusKind::Timeless);
        if members().any(|c| c.leader) {
            members().filter(|c| c.leader).all(done)
        } else {
            members().all(done)
        }
    }

    fn side_defeated(&self) -> bool {
        [Side::Party, Side::Enemies]
            .into_iter()
            .any(|side| self.side_out(side))
    }

    /// Ends the battle if a side is out. Party defeat wins a tie.
    fn settle(&mut self, events: &mut Vec<BattleEvent>) -> bool {
        if self.outcome.is_some() {
            return true;
        }
        let outcome = if self.side_out(Side::Party) {
            Outcome::Defeat
        } else if self.side_out(Side::Enemies) {
            Outcome::Victory
        } else {
            return false;
        };
        // The servants of a fallen leader fall with it.
        let standing: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| c.side == Side::Enemies && !c.is_out())
            .map(|c| c.id)
            .collect();
        if outcome == Outcome::Victory {
            for id in standing {
                self.knock_out(id, events);
            }
        }
        self.outcome = Some(outcome);
        events.push(BattleEvent::BattleEnded { outcome });
        true
    }

    pub(crate) fn combatant_mut(&mut self, id: CombatantId) -> &mut Combatant {
        &mut self.combatants[usize::from(id.0)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Affinity;
    use crate::ai::{Ai, AiAct, AiPhase, AiProfile, AiRule, Condition, IntentCommand, TargetPick};
    use crate::element::Element;
    use crate::status::StatusTimer;
    use crate::test_support::{catalog_setup, fighter, run_until, until_queued};

    fn player_battle(seed: u64) -> Battle {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        Battle::new(setup, seed, PartyControl::Player).unwrap()
    }

    const HERO: CombatantId = CombatantId(0);
    const WOLF: CombatantId = CombatantId(1);

    #[test]
    fn thrift_cuts_the_mp_cost_down_to_a_tenth_and_never_to_nothing() {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 1, PartyControl::Player).unwrap();
        battle.combatant_mut(HERO).passives = vec![Passive::Thrift { percent: 50 }];
        assert_eq!(battle.thrifty(HERO, 10), 5);
        battle.combatant_mut(HERO).passives = vec![Passive::Thrift { percent: 99 }];
        assert_eq!(battle.thrifty(HERO, 100), 10);
        assert_eq!(battle.thrifty(HERO, 1), 1);
        assert_eq!(battle.thrifty(WOLF, 7), 7);
    }

    #[test]
    fn channel_pays_half_the_mp_rounded_up_at_its_chance() {
        let mut battle = player_battle(1);
        assert_eq!(battle.channeled(HERO, 15), 15);
        battle.combatant_mut(HERO).passives = vec![Passive::Channel { percent: 100 }];
        assert_eq!(battle.channeled(HERO, 15), 8);
        assert_eq!(battle.channeled(HERO, 10), 5);
    }

    /// Keeps an enemy from acting during a test.
    fn put_to_sleep(battle: &mut Battle, id: CombatantId) {
        battle
            .combatant_mut(id)
            .statuses
            .push(ActiveStatus::new(StatusKind::Sleep, Some(10_000)));
    }

    #[test]
    fn ai_battles_are_deterministic_and_finish() {
        let run = |seed| {
            let setup = catalog_setup(
                vec![fighter("hero"), fighter("mage")],
                vec![fighter("wolf"), fighter("wolf")],
            );
            let mut battle = Battle::new(setup, seed, PartyControl::Ai).unwrap();
            let mut log = Vec::new();
            for _ in 0..5000 {
                log.extend(battle.step());
                if battle.outcome().is_some() {
                    break;
                }
            }
            (battle.outcome(), log)
        };

        let (outcome, first) = run(42);
        let (_, second) = run(42);

        assert!(outcome.is_some(), "battle did not finish");
        assert_eq!(first, second);
    }

    #[test]
    fn a_hero_without_a_command_attacks_when_its_gauge_fills() {
        let mut battle = player_battle(1);
        assert_eq!(battle.awaiting_command().collect::<Vec<_>>(), vec![HERO]);

        let events = until_queued(&mut battle, HERO);

        assert!(events.contains(&BattleEvent::ActionQueued {
            actor: HERO,
            action: ActionId::new("attack"),
            item: None,
        }));
    }

    #[test]
    fn opening_gauges_start_anywhere_up_to_90_percent() {
        for seed in 0..50 {
            let battle = player_battle(seed);
            for combatant in battle.combatants() {
                assert!(combatant.atb() <= ATB_FULL / 100 * 90);
            }
        }
    }

    #[test]
    fn enemies_choose_before_the_first_tick() {
        let battle = player_battle(1);

        assert!(battle.announced_intent(WOLF).is_some());
        assert!(battle.announced_intent(HERO).is_none());
    }

    #[test]
    fn a_party_ambush_holds_time_until_every_hero_has_a_command() {
        let mut setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        setup.encounter.opening = Opening::PartyAmbush;
        let mut battle = Battle::new(setup, 1, PartyControl::Player).unwrap();
        let hero = battle.combatant(HERO).unwrap().atb();
        assert!((ATB_FULL / 100 * 60..=ATB_FULL / 100 * 90).contains(&hero));
        assert_eq!(battle.combatant(WOLF).unwrap().atb(), 0);
        assert!(battle.holds_for_ambush());

        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();

        assert!(!battle.holds_for_ambush());
    }

    #[test]
    fn an_attack_is_queued_then_executed() {
        let mut battle = player_battle(1);
        put_to_sleep(&mut battle, WOLF);

        let chosen = battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();
        let events = run_until(&mut battle, |e| matches!(e, BattleEvent::Damaged { .. }));

        assert!(matches!(chosen[..], [BattleEvent::CommandChosen { .. }]));
        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::ActionStarted { actor: HERO, targets, .. } if targets == &[WOLF]
        )));
        assert!(battle.combatant(WOLF).unwrap().hp() < 300);
    }

    #[test]
    fn a_second_command_needs_the_first_withdrawn() {
        let mut battle = player_battle(1);
        let attack = |actor| Command {
            actor,
            kind: CommandKind::Attack,
            target: Some(WOLF),
        };
        battle.submit(&attack(HERO)).unwrap();

        assert_eq!(
            battle.submit(&attack(HERO)),
            Err(CommandError::CannotCommand(HERO))
        );
        assert_eq!(
            battle.submit(&attack(WOLF)),
            Err(CommandError::NotPlayerControlled(WOLF))
        );
    }

    #[test]
    fn targets_must_match_the_action() {
        let mut battle = player_battle(1);

        let at_self = battle.submit(&Command {
            actor: HERO,
            kind: CommandKind::Attack,
            target: Some(HERO),
        });
        let without_target = battle.submit(&Command {
            actor: HERO,
            kind: CommandKind::Attack,
            target: None,
        });

        assert_eq!(at_self, Err(CommandError::InvalidTarget(HERO)));
        assert_eq!(without_target, Err(CommandError::MissingTarget));
    }

    #[test]
    fn spells_need_mp_and_no_silence() {
        let mut battle = player_battle(1);
        let fire = Command {
            actor: HERO,
            kind: CommandKind::Action {
                id: ActionId::new("fire"),
            },
            target: Some(WOLF),
        };

        battle.combatant_mut(HERO).mp = 1;
        assert!(matches!(
            battle.submit(&fire),
            Err(CommandError::NotEnoughMp { needed: 4, .. })
        ));

        battle.combatant_mut(HERO).mp = 50;
        battle
            .combatant_mut(HERO)
            .statuses
            .push(ActiveStatus::new(StatusKind::Silence, Some(100)));
        assert_eq!(battle.submit(&fire), Err(CommandError::Silenced(HERO)));
    }

    #[test]
    fn exhaust_blocks_technics_but_not_spells() {
        let mut battle = player_battle(1);
        battle
            .combatant_mut(HERO)
            .actions
            .push(ActionId::new("slash"));
        battle.combatant_mut(HERO).mp = 50;
        battle
            .combatant_mut(HERO)
            .statuses
            .push(ActiveStatus::new(StatusKind::Exhaust, Some(100)));
        let using = |id: &str| Command {
            actor: HERO,
            kind: CommandKind::Action {
                id: ActionId::new(id),
            },
            target: Some(WOLF),
        };

        assert_eq!(
            battle.submit(&using("slash")),
            Err(CommandError::Exhausted(HERO))
        );
        assert!(battle.submit(&using("fire")).is_ok());
    }

    #[test]
    fn items_are_reserved_when_queued() {
        let mut battle = player_battle(1);
        let potion = ItemId::new("potion");

        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Item { id: potion.clone() },
                target: Some(HERO),
            })
            .unwrap();

        assert_eq!(battle.inventory()[&potion], 1);
    }

    #[test]
    fn a_used_up_item_stays_in_the_inventory_at_zero() {
        let mut battle = player_battle(1);
        let potion = ItemId::new("potion");
        battle.inventory.insert(potion.clone(), 1);

        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Item { id: potion.clone() },
                target: Some(HERO),
            })
            .unwrap();

        assert_eq!(battle.inventory().get(&potion), Some(&0));
    }

    #[test]
    fn a_combatant_can_enter_with_the_hp_and_mp_it_carries() {
        let mut hero = fighter("hero");
        hero.hp = Some(7);
        hero.mp = Some(0);
        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);

        let battle = Battle::new(setup, 1, PartyControl::Player).unwrap();

        assert_eq!(battle.combatants()[0].hp(), 7);
        assert_eq!(battle.combatants()[0].mp(), 0);
    }

    #[test]
    fn entering_with_zero_or_too_much_hp_is_refused() {
        for hp in [0, 60_000] {
            let mut hero = fighter("hero");
            hero.hp = Some(hp);
            let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);

            assert!(matches!(
                Battle::new(setup, 1, PartyControl::Player),
                Err(SetupError::InvalidStats { .. })
            ));
        }
    }

    #[test]
    fn gauges_that_fill_on_the_same_tick_all_act_on_it() {
        let mut battle = player_battle(1);
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();
        battle.combatant_mut(HERO).atb = ATB_FULL - 1;
        battle.combatant_mut(WOLF).atb = ATB_FULL - 1;

        let events = battle.step();

        let acted: Vec<CombatantId> = events
            .iter()
            .filter_map(|e| match e {
                BattleEvent::ActionStarted { actor, .. } => Some(*actor),
                _ => None,
            })
            .collect();
        assert_eq!(acted, vec![HERO, WOLF], "no one waits for another's action");
        assert!(battle.queue.is_empty());
    }

    #[test]
    fn a_misfortune_puts_its_status_on_the_wearer_after_its_action() {
        let mut battle = player_battle(1);
        battle.combatant_mut(HERO).passives = vec![Passive::Misfortune {
            status: StatusKind::Sleep,
            percent: 100,
            duration_ticks: 30,
        }];
        let mut events = Vec::new();
        battle
            .perform(HERO, &CommandKind::Attack, Some(WOLF), &mut events)
            .unwrap();
        battle.run_queue(&mut events);

        assert!(
            battle
                .combatant(HERO)
                .unwrap()
                .has_status(StatusKind::Sleep)
        );
        assert!(
            !battle
                .combatant(WOLF)
                .unwrap()
                .has_status(StatusKind::Sleep)
        );
    }

    #[test]
    fn a_knockout_cancels_queued_actions_and_returns_items() {
        let mut battle = player_battle(1);
        let potion = ItemId::new("potion");
        let mut events = Vec::new();
        // Queued, and knocked out by an action earlier in the same tick.
        battle
            .perform(
                HERO,
                &CommandKind::Item { id: potion.clone() },
                Some(HERO),
                &mut events,
            )
            .unwrap();
        battle.knock_out(HERO, &mut events);

        assert!(battle.queue.is_empty());
        assert_eq!(battle.inventory()[&potion], 2);
        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::ActionCancelled {
                reason: CancelReason::ActorKnockedOut,
                ..
            }
        )));
    }

    #[test]
    fn withdrawing_empties_the_gauge_and_returns_the_item() {
        let mut battle = player_battle(1);
        let potion = ItemId::new("potion");
        battle.combatant_mut(HERO).atb = 5000;
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Item { id: potion.clone() },
                target: Some(HERO),
            })
            .unwrap();

        let events = battle.withdraw(HERO).unwrap();

        assert_eq!(
            events,
            vec![BattleEvent::ActionCancelled {
                actor: HERO,
                action: ActionId::new("potion"),
                item: Some(potion.clone()),
                reason: CancelReason::Withdrawn,
            }]
        );
        assert_eq!(battle.inventory()[&potion], 2);
        assert_eq!(battle.combatant(HERO).unwrap().atb(), 0);
        assert_eq!(battle.announced_intent(HERO), None);
        assert_eq!(
            battle.withdraw(HERO),
            Err(CommandError::NothingToWithdraw(HERO))
        );
    }

    #[test]
    fn a_command_that_already_runs_cannot_be_withdrawn() {
        let mut battle = player_battle(1);
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();
        until_queued(&mut battle, HERO);

        assert_eq!(
            battle.withdraw(HERO),
            Err(CommandError::NothingToWithdraw(HERO))
        );
    }

    #[test]
    fn a_chosen_command_is_announced_like_an_intent() {
        let mut battle = player_battle(1);
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();

        assert_eq!(
            battle.announced_intent(HERO),
            Some(crate::AnnouncedIntent {
                command: IntentCommand::Action {
                    id: ActionId::new("attack")
                },
                target: crate::IntentTarget::One { target: WOLF },
            })
        );
    }

    #[test]
    fn guard_halves_some_physical_hits() {
        let mut hero = fighter("hero");
        hero.passives = vec![Passive::Guard { percent: 15 }];
        hero.stats.max_hp = 9999;
        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 9, PartyControl::Player).unwrap();
        put_to_sleep(&mut battle, HERO);

        let (mut guarded, mut hits) = (0, 0);
        for _ in 0..20_000 {
            for event in battle.step() {
                if let BattleEvent::Damaged {
                    target: HERO,
                    guarded: was_guarded,
                    ..
                } = event
                {
                    hits += 1;
                    guarded += u32::from(was_guarded);
                }
            }
            // Asleep, the hero could not guard; keep it awake and idle.
            battle.combatant_mut(HERO).remove_status(StatusKind::Sleep);
            battle.combatant_mut(HERO).atb = 0;
        }

        assert!(hits > 100, "only {hits} hits");
        let percent = guarded * 100 / hits;
        assert!((10..=22).contains(&percent), "guarded {percent}%");
    }

    #[test]
    fn enemy_ambush_turns_the_party_away_until_its_gauges_fill() {
        let mut setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        setup.encounter.opening = Opening::EnemyAmbush;
        let mut battle = Battle::new(setup, 1, PartyControl::Player).unwrap();

        assert!(
            battle
                .combatant(HERO)
                .unwrap()
                .has_status(StatusKind::Distracted)
        );
        assert_eq!(battle.combatant(HERO).unwrap().atb(), 0);
        assert!(battle.combatant(WOLF).unwrap().atb() >= ATB_FULL / 100 * 60);

        // The wolf acts first; its first hit lands on a Distracted hero.
        let events = run_until(&mut battle, |e| matches!(e, BattleEvent::Damaged { .. }));
        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::Damaged {
                target: HERO,
                distracted: true,
                ..
            }
        )));
        assert!(
            !battle
                .combatant(HERO)
                .unwrap()
                .has_status(StatusKind::Distracted)
        );
    }

    #[test]
    fn distracted_ends_when_the_own_gauge_fills() {
        let mut battle = player_battle(1);
        put_to_sleep(&mut battle, WOLF);
        battle
            .combatant_mut(HERO)
            .statuses
            .push(ActiveStatus::new(StatusKind::Distracted, None));

        let events = until_queued(&mut battle, HERO);

        assert!(events.contains(&BattleEvent::StatusRemoved {
            target: HERO,
            status: StatusKind::Distracted,
            reason: StatusEndReason::GaugeFull,
        }));
    }

    #[test]
    fn poison_takes_5_half_the_level_and_three_times_the_magic_of_its_giver_every_2_seconds() {
        let mut battle = player_battle(1);
        let mut events = Vec::new();
        let placement = crate::conditions::Placement {
            by: Some(WOLF),
            ..crate::conditions::Placement::plain(StatusKind::Poison, Some(1000))
        };
        battle.place_status(HERO, placement, false, &mut events);

        let events = run_until(&mut battle, |e| {
            matches!(e, BattleEvent::PoisonDamaged { .. })
        });

        assert_eq!(battle.tick(), 20);
        // The wolf: level 10, Magic 20.
        assert!(events.contains(&BattleEvent::PoisonDamaged {
            target: HERO,
            amount: 5 + 5 + 3 * 20
        }));
    }

    #[test]
    fn a_status_timer_counts_down_and_keeps_its_duration() {
        let mut battle = player_battle(1);
        battle
            .combatant_mut(HERO)
            .statuses
            .push(ActiveStatus::new(StatusKind::Silence, Some(50)));

        for _ in 0..20 {
            battle.step();
        }

        let timers: Vec<_> = battle.combatant(HERO).unwrap().statuses().collect();
        assert_eq!(
            timers,
            vec![(
                StatusKind::Silence,
                Some(StatusTimer {
                    remaining_ticks: 30,
                    duration_ticks: 50
                })
            )]
        );
    }

    fn impetus_with(battle: &mut Battle, charges: u16) {
        let mut events = Vec::new();
        let placement = crate::conditions::Placement {
            potency: charges,
            ..crate::conditions::Placement::plain(StatusKind::Impetus, None)
        };
        battle.place_status(HERO, placement, false, &mut events);
    }

    /// How much the hero's gauge gains in one step.
    fn gain(battle: &mut Battle) -> u32 {
        let before = battle.combatant(HERO).unwrap().atb();
        battle.step();
        battle.combatant(HERO).unwrap().atb() - before
    }

    #[test]
    fn an_impetus_charge_waits_for_an_empty_gauge_and_is_spent_when_it_fills() {
        let mut battle = player_battle(1);
        put_to_sleep(&mut battle, WOLF);
        battle.combatant_mut(HERO).atb = 100;
        let normal = gain(&mut battle);
        impetus_with(&mut battle, 2);

        assert_eq!(gain(&mut battle), normal, "a half-full gauge runs on");
        until_queued(&mut battle, HERO);
        assert_eq!(
            battle.combatant(HERO).unwrap().charges(StatusKind::Impetus),
            Some(2)
        );

        battle.combatant_mut(HERO).reset_turn();
        assert_eq!(gain(&mut battle), 2 * normal, "the next fill is hasted");
        until_queued(&mut battle, HERO);
        assert_eq!(
            battle.combatant(HERO).unwrap().charges(StatusKind::Impetus),
            Some(1)
        );

        battle.combatant_mut(HERO).reset_turn();
        let events = until_queued(&mut battle, HERO);
        assert!(events.contains(&BattleEvent::StatusRemoved {
            target: HERO,
            status: StatusKind::Impetus,
            reason: StatusEndReason::Spent,
        }));
        battle.combatant_mut(HERO).reset_turn();
        assert_eq!(gain(&mut battle), normal);
    }

    #[test]
    fn an_impetus_on_an_empty_gauge_counts_at_once() {
        let normal = {
            let mut plain = player_battle(1);
            put_to_sleep(&mut plain, WOLF);
            plain.combatant_mut(HERO).atb = 0;
            gain(&mut plain)
        };
        let mut battle = player_battle(1);
        put_to_sleep(&mut battle, WOLF);
        battle.combatant_mut(HERO).atb = 0;
        impetus_with(&mut battle, 1);

        assert_eq!(gain(&mut battle), 2 * normal);
    }

    #[test]
    fn sleep_stops_the_gauge() {
        let mut battle = player_battle(1);
        battle
            .combatant_mut(HERO)
            .statuses
            .push(ActiveStatus::new(StatusKind::Sleep, Some(1000)));
        let before = battle.combatant(HERO).unwrap().atb();

        battle.step();

        assert_eq!(battle.combatant(HERO).unwrap().atb(), before);
    }

    #[test]
    fn a_target_knocked_out_before_execution_is_replaced() {
        let setup = catalog_setup(
            vec![fighter("hero")],
            vec![fighter("wolf"), fighter("wolf")],
        );
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();
        let mut ignored = Vec::new();
        battle.knock_out(WOLF, &mut ignored);

        let events = run_until(&mut battle, |e| {
            matches!(e, BattleEvent::ActionStarted { actor: HERO, .. })
        });

        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::ActionStarted { actor: HERO, targets, .. } if targets == &[CombatantId(2)]
        )));
    }

    #[test]
    fn revive_only_targets_knocked_out_allies() {
        let setup = catalog_setup(
            vec![fighter("hero"), fighter("mage")],
            vec![fighter("wolf")],
        );
        let mut battle = Battle::new(setup, 1, PartyControl::Player).unwrap();
        let feather = battle.actions[&ActionId::new("revive-feather")].clone();
        assert!(matches!(feather.effect, Effect::Revive { .. }));

        assert!(!battle.is_eligible(HERO, &feather, CombatantId(1)));
        let mut ignored = Vec::new();
        battle.knock_out(CombatantId(1), &mut ignored);
        assert!(battle.is_eligible(HERO, &feather, CombatantId(1)));
    }

    /// A combatant that follows one rule (and attacks otherwise).
    fn with_rule(name: &str, when: Condition, id: &str, target: TargetPick) -> CombatantSetup {
        let mut setup = fighter(name);
        setup.actions.push(ActionId::new(id));
        setup.ai = Some(Ai::Script(AiProfile {
            phases: vec![AiPhase {
                from_hp_percent: 100,
                rules: vec![
                    AiRule {
                        when,
                        weight: 1,
                        act: AiAct::Action {
                            id: ActionId::new(id),
                        },
                        target,
                    },
                    AiRule {
                        when: Condition::Always,
                        weight: 1,
                        act: AiAct::Attack,
                        target: TargetPick::RandomOpponent,
                    },
                ],
            }],
        }));
        setup
    }

    #[test]
    fn a_guest_acts_on_its_own_while_the_player_commands_the_rest() {
        let mut guest = fighter("guard");
        guest.guest = true;
        let setup = catalog_setup(vec![fighter("hero"), guest], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        let guard = CombatantId(1);

        assert!(!battle.combatant(guard).unwrap().player_controlled);
        run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { actor, .. } if *actor == guard),
        );
        assert!(battle.awaiting_command().all(|id| id != guard));
    }

    #[test]
    fn cover_takes_most_single_target_hits_meant_for_an_ally() {
        let knight = with_rule(
            "knight",
            Condition::UserLacksStatus {
                status: StatusKind::Cover,
            },
            "cover",
            TargetPick::User,
        );
        let mut party = fighter("hero");
        party.stats.max_hp = 9999;
        let mut knight = knight;
        knight.stats.max_hp = 9999;
        knight.guest = true;
        // A wolf that lasts, so the count is not left to a few blows.
        let mut wolf = fighter("wolf");
        wolf.stats.max_hp = 99_999;
        let setup = catalog_setup(vec![party, knight], vec![wolf]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        let knight = CombatantId(1);

        let mut hero_hit = 0;
        let mut covered = 0;
        for _ in 0..20_000 {
            for event in battle.step() {
                match event {
                    BattleEvent::Covered {
                        protector,
                        protected,
                    } => {
                        assert_eq!((protector, protected), (knight, HERO));
                        covered += 1;
                    }
                    BattleEvent::Damaged { target, .. } if target == HERO => hero_hit += 1,
                    _ => {}
                }
            }
            // The hero only stands there to be protected.
            battle.combatant_mut(HERO).atb = 0;
        }

        assert!(covered > 0, "Cover never took a hit");
        assert!(
            covered > hero_hit,
            "covered {covered}, hero still hit {hero_hit}"
        );
    }

    #[test]
    fn a_fallen_leader_takes_its_servants_with_it() {
        let mut boss = fighter("lich");
        boss.leader = true;
        let setup = catalog_setup(vec![fighter("hero")], vec![boss, fighter("zombie")]);
        let mut battle = Battle::new(setup, 1, PartyControl::Player).unwrap();
        let mut events = Vec::new();

        battle.knock_out(CombatantId(1), &mut events);
        events.extend(battle.step());

        assert_eq!(battle.outcome(), Some(Outcome::Victory));
        assert!(events.contains(&BattleEvent::KnockedOut {
            combatant: CombatantId(2)
        }));
    }

    #[test]
    fn devour_feeds_on_the_named_ally_and_never_on_another() {
        let mut lich = with_rule(
            "lich",
            Condition::UserHpBelow { percent: 50 },
            "devour",
            TargetPick::AllyNamed {
                name: "zombie".to_owned(),
            },
        );
        lich.hp = Some(100);
        let setup = catalog_setup(
            vec![fighter("hero")],
            vec![lich, fighter("skeleton"), fighter("zombie")],
        );
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let (lich, skeleton, zombie) = (CombatantId(1), CombatantId(2), CombatantId(3));

        let events = run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { actor, .. } if *actor == lich),
        );

        assert!(events.contains(&BattleEvent::KnockedOut { combatant: zombie }));
        assert_eq!(battle.combatant(lich).unwrap().hp(), 300);
        assert!(!battle.combatant(skeleton).unwrap().is_knocked_out());
    }

    #[test]
    fn reanimate_raises_a_fallen_ally_as_another_creature() {
        let lich = with_rule(
            "lich",
            Condition::AllyKnockedOut,
            "raise",
            TargetPick::KnockedOutAllyNamed {
                name: "zombie".to_owned(),
            },
        );
        let setup = catalog_setup(vec![fighter("hero")], vec![lich, fighter("zombie")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let zombie = CombatantId(2);
        let mut ignored = Vec::new();
        battle.knock_out(zombie, &mut ignored);

        run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::Revived { target, .. } if *target == zombie),
        );

        let raised = battle.combatant(zombie).unwrap();
        assert_eq!(raised.name(), "skeleton");
        assert_eq!(raised.hp(), 300);
    }

    #[test]
    fn a_called_creature_takes_the_place_of_a_fallen_ally() {
        let chief = with_rule("chief", Condition::Always, "call", TargetPick::User);
        let setup = catalog_setup(vec![fighter("hero")], vec![chief, fighter("goblin")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let goblin = CombatantId(2);
        let mut ignored = Vec::new();
        battle.knock_out(goblin, &mut ignored);

        run_until(&mut battle, |e| matches!(e, BattleEvent::Summoned { .. }));

        assert_eq!(battle.combatants().len(), 3);
        let called = battle.combatant(goblin).unwrap();
        assert_eq!(called.name(), "skeleton");
        assert!(!called.is_out());
    }

    #[test]
    fn a_once_per_battle_call_brings_several_at_once_and_never_again() {
        let chief = with_rule(
            "chief",
            Condition::UsedFewerThan { times: 1 },
            "call",
            TargetPick::User,
        );
        let mut setup = catalog_setup(vec![fighter("hero")], vec![chief]);
        if let Some(call) = setup.actions.get_mut(&ActionId::new("call")) {
            call.effect = Effect::Summon {
                forms: vec!["skeleton".to_owned()],
                up_to: 3,
                count: 3,
                single: Vec::new(),
            };
        }
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let chief = CombatantId(1);

        let events = run_until(&mut battle, |e| matches!(e, BattleEvent::Summoned { .. }));

        let called = events
            .iter()
            .filter(|e| matches!(e, BattleEvent::Summoned { .. }))
            .count();
        assert_eq!(called, 2, "up to 3 standing: the chief and two more");
        assert_eq!(battle.decide(chief).0, CommandKind::Attack);
        // Called ones are summons: no experience and no loot for them.
        assert!(!battle.combatants()[1].summoned());
        assert!(battle.combatants()[2..].iter().all(Combatant::summoned));
    }

    #[test]
    fn a_call_draws_each_creature_from_its_forms() {
        let chief = with_rule("chief", Condition::Always, "call", TargetPick::User);
        let mut setup = catalog_setup(vec![fighter("hero")], vec![chief]);
        setup
            .encounter
            .forms
            .insert("zombie".to_owned(), fighter("zombie"));
        if let Some(call) = setup.actions.get_mut(&ActionId::new("call")) {
            call.effect = Effect::Summon {
                forms: vec!["skeleton".to_owned(), "zombie".to_owned()],
                up_to: 2,
                count: 1,
                single: Vec::new(),
            };
        }
        let mut names = std::collections::BTreeSet::new();
        for seed in 0..20 {
            let mut battle = Battle::new(setup.clone(), seed, PartyControl::Player).unwrap();
            run_until(&mut battle, |e| matches!(e, BattleEvent::Summoned { .. }));
            names.insert(battle.combatant(CombatantId(2)).unwrap().name().to_owned());
        }
        assert_eq!(
            names,
            ["skeleton", "zombie"]
                .map(str::to_owned)
                .into_iter()
                .collect()
        );
    }

    #[test]
    fn calls_stop_once_enough_of_the_side_stand() {
        let chief = with_rule("chief", Condition::Always, "call", TargetPick::User);
        let setup = catalog_setup(vec![fighter("hero")], vec![chief]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let call = battle.actions[&ActionId::new("call")].clone();
        let chief = CombatantId(1);

        for joined in [2, 3] {
            run_until(
                &mut battle,
                |e| matches!(e, BattleEvent::Summoned { combatant, .. } if combatant.0 == joined),
            );
        }

        assert_eq!(battle.combatants().len(), 4);
        assert!(!battle.is_eligible(chief, &call, chief));
    }

    #[test]
    fn a_foe_immune_to_plain_attacks_still_takes_spells() {
        let mut spirit = fighter("spirit");
        spirit.immune_to = vec![ActionCategory::Attack];
        let setup = catalog_setup(vec![fighter("hero")], vec![spirit]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        let spirit = CombatantId(1);
        let mut events = Vec::new();
        let attack = battle.actions[&ActionId::new("attack")].clone();
        battle.queue.push_back(QueuedAction {
            actor: HERO,
            action: ActionId::new("attack"),
            item: None,
            target: Some(spirit),
        });
        let queued = battle.queue.pop_front().unwrap();
        battle.execute(queued, &mut events);

        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::Damaged { target, amount: 0, affinity: Some(Affinity::Immune), .. } if *target == spirit
        )));
        assert_eq!(battle.combatant(spirit).unwrap().hp(), 300);
        assert_eq!(attack.category, ActionCategory::Attack);

        battle.apply_effect(
            HERO,
            spirit,
            &battle.actions[&ActionId::new("fire")].effect.clone(),
            crate::effects::Delivery::default(),
            &mut Vec::new(),
        );
        assert!(battle.combatant(spirit).unwrap().hp() < 300);
    }

    #[test]
    fn out_of_time_the_gauge_stands_still_and_a_whole_party_loses() {
        let mut battle = player_battle(3);
        let mut events = Vec::new();
        battle
            .submit(&Command {
                actor: HERO,
                kind: CommandKind::Attack,
                target: Some(WOLF),
            })
            .unwrap();
        battle.apply_status(HERO, StatusKind::Timeless, None, &mut events);

        assert_eq!(
            battle.withdraw(HERO),
            Err(CommandError::NothingToWithdraw(HERO))
        );
        let atb = battle.combatant(HERO).unwrap().atb;
        let _ = battle.step();
        assert_eq!(battle.combatant(HERO).unwrap().atb, atb, "frozen");
        assert_eq!(battle.outcome(), Some(Outcome::Defeat));
    }

    #[test]
    fn a_line_said_once_stops_time_until_the_player_reads_it() {
        let mut spirit = fighter("spirit");
        spirit.immune_to = vec![ActionCategory::Attack];
        spirit.lines = vec![crate::setup::FoeLine {
            when: crate::setup::LineTrigger::ShrugsOff,
            speaker: "sage".to_owned(),
            message: "battle-mana-only".to_owned(),
        }];
        let setup = catalog_setup(vec![fighter("hero"), fighter("sage")], vec![spirit]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        let spirit = CombatantId(2);
        let hit = |battle: &mut Battle| {
            let mut events = Vec::new();
            battle.execute(
                QueuedAction {
                    actor: HERO,
                    action: ActionId::new("attack"),
                    item: None,
                    target: Some(spirit),
                },
                &mut events,
            );
            events
        };

        let events = hit(&mut battle);
        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::LineSaid { speaker, .. } if *speaker == CombatantId(1)
        )));
        let tick = battle.tick();
        assert_eq!(battle.step(), Vec::new());
        assert_eq!(battle.tick(), tick, "time stands still");

        assert!(battle.continue_after_line().is_ok());
        assert!(battle.line().is_none());
        assert!(
            !hit(&mut battle)
                .iter()
                .any(|e| matches!(e, BattleEvent::LineSaid { .. })),
            "once per battle"
        );
        assert_eq!(battle.continue_after_line(), Err(CommandError::NoLine));
    }

    #[test]
    fn focus_and_an_element_boost_raise_the_damage_dealt() {
        let hit = |focus: bool, boost: u8| {
            let mut hero = fighter("hero");
            hero.element_boost = BTreeMap::from([(Element::Fire, boost)]);
            let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);
            let mut battle = Battle::new(setup, 9, PartyControl::Player).unwrap();
            if focus {
                battle.apply_status(HERO, StatusKind::Focus, Some(600), &mut Vec::new());
            }
            let fire = battle.actions[&ActionId::new("fire")].effect.clone();
            battle.apply_effect(
                HERO,
                CombatantId(1),
                &fire,
                crate::effects::Delivery::default(),
                &mut Vec::new(),
            );
            300 - battle.combatant(CombatantId(1)).unwrap().hp()
        };

        let plain = hit(false, 0);
        assert!(hit(true, 0) > plain, "Focus");
        assert!(hit(false, 20) > plain, "a fire boost");
    }

    #[test]
    fn a_foe_falling_low_offers_an_escape_for_a_while() {
        let mut elemental = fighter("elemental");
        elemental.escape_offer = Some(crate::setup::EscapeOffer {
            at_hp_percent: 70,
            seconds: 2,
            message: "battle-run".to_owned(),
        });
        let setup = catalog_setup(vec![fighter("hero")], vec![elemental]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        assert_eq!(battle.escape(), Err(CommandError::NoEscape));
        let mut events = Vec::new();

        battle.combatant_mut(CombatantId(1)).hp = 200;
        battle.offer_escape(CombatantId(1), &mut events);

        assert!(
            events
                .iter()
                .any(|e| matches!(e, BattleEvent::EscapeOffered { seconds: 2, .. }))
        );
        let mut ran = battle.clone();
        assert!(ran.escape().is_ok());
        assert_eq!(ran.outcome(), Some(Outcome::Escaped));
        assert!(matches!(
            ran.record().inputs.last().map(|i| &i.input),
            Some(PlayerInput::Escape)
        ));

        run_until(&mut battle, |e| *e == BattleEvent::EscapeClosed);
        assert_eq!(battle.escape(), Err(CommandError::NoEscape));
    }

    #[test]
    fn staying_closes_the_offer_and_the_foe_knows_the_party_stayed() {
        let mut elemental = fighter("elemental");
        elemental.escape_offer = Some(crate::setup::EscapeOffer {
            at_hp_percent: 70,
            seconds: 15,
            message: "battle-run".to_owned(),
        });
        let setup = catalog_setup(vec![fighter("hero")], vec![elemental]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        assert_eq!(battle.stay(), Err(CommandError::NoEscape));
        battle.combatant_mut(CombatantId(1)).hp = 200;
        battle.offer_escape(CombatantId(1), &mut Vec::new());
        assert!(!battle.escape_turned_down);

        let events = battle.stay().unwrap();

        assert_eq!(events, vec![BattleEvent::EscapeClosed]);
        assert!(battle.escape_window().is_none());
        assert!(battle.escape_turned_down);
        assert!(matches!(
            battle.record().inputs.last().map(|i| &i.input),
            Some(PlayerInput::Stay)
        ));
    }

    #[test]
    fn what_a_foe_called_falls_with_it() {
        let chief = with_rule("chief", Condition::Always, "call", TargetPick::User);
        let setup = catalog_setup(vec![fighter("hero")], vec![chief, fighter("wolf")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let chief = CombatantId(1);
        run_until(&mut battle, |e| matches!(e, BattleEvent::Summoned { .. }));
        let called: Vec<CombatantId> = battle
            .combatants()
            .iter()
            .filter(|c| c.summoned())
            .map(|c| c.id)
            .collect();
        assert_ne!(called, Vec::<CombatantId>::new());

        let mut events = Vec::new();
        battle.knock_out(chief, &mut events);

        for id in called {
            assert!(
                battle.combatant(id).unwrap().is_out(),
                "{id:?} still stands"
            );
        }
        assert!(
            !battle.combatant(CombatantId(2)).unwrap().is_out(),
            "not called, it stays"
        );
    }

    #[test]
    fn a_single_form_stands_once_at_a_time() {
        let chief = with_rule("chief", Condition::Always, "call", TargetPick::User);
        let mut setup = catalog_setup(vec![fighter("hero")], vec![chief]);
        setup
            .encounter
            .forms
            .insert("zombie".to_owned(), fighter("zombie"));
        if let Some(call) = setup.actions.get_mut(&ActionId::new("call")) {
            call.effect = Effect::Summon {
                forms: vec!["skeleton".to_owned(), "zombie".to_owned()],
                up_to: 8,
                count: 4,
                single: vec!["zombie".to_owned()],
            };
        }
        for seed in 0..20 {
            let mut battle = Battle::new(setup.clone(), seed, PartyControl::Player).unwrap();
            run_until(&mut battle, |e| matches!(e, BattleEvent::Summoned { .. }));
            let zombies = battle
                .combatants()
                .iter()
                .filter(|c| c.name() == "zombie" && !c.is_out())
                .count();
            assert!(zombies <= 1, "seed {seed}: {zombies} zombies");
        }
    }

    #[test]
    fn a_great_blow_leaves_its_user_winded_for_one_gauge_fill() {
        let caster = with_rule(
            "caster",
            Condition::Always,
            "fire",
            TargetPick::RandomOpponent,
        );
        let mut setup = catalog_setup(vec![fighter("hero")], vec![caster]);
        if let Some(fire) = setup.actions.get_mut(&ActionId::new("fire")) {
            fire.shape.slow_after = 75;
        }
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let caster = CombatantId(1);
        let gain = |battle: &mut Battle| {
            battle.combatant_mut(caster).atb = 0;
            battle.fill_gauges(&mut Vec::new());
            battle.combatant(caster).unwrap().atb
        };
        let rested = gain(&mut battle);

        run_until(&mut battle, |e| {
            matches!(e, BattleEvent::ActionStarted { actor, action, .. }
                if *actor == caster && action.as_str() == "fire")
        });

        assert_eq!(battle.combatant(caster).unwrap().winded, 75);
        assert_eq!(gain(&mut battle), rested / 4);
        battle.combatant_mut(caster).atb = ATB_FULL - 1;
        battle.fill_gauges(&mut Vec::new());
        assert_eq!(battle.combatant(caster).unwrap().winded, 0, "one fill only");
    }

    #[test]
    fn a_guest_chooses_again_after_an_action_but_a_foe_keeps_its_intent() {
        let mut guest = fighter("guard");
        guest.guest = true;
        let setup = catalog_setup(vec![fighter("hero"), guest], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let (guest, wolf) = (CombatantId(1), CombatantId(2));
        battle.refresh_intent(guest);
        battle.refresh_intent(wolf);

        battle.rethink_gambits();

        assert!(battle.combatant(guest).unwrap().intent.is_none());
        assert!(battle.combatant(wolf).unwrap().intent.is_some());
    }

    #[test]
    fn a_forlorn_foe_fills_its_gauge_slower_once_alone() {
        let mut chief = fighter("chief");
        chief.passives = vec![Passive::Forlorn { percent: 50 }];
        let setup = catalog_setup(vec![fighter("hero")], vec![chief, fighter("goblin")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let chief = CombatantId(1);
        let gain = |battle: &mut Battle| {
            battle.combatant_mut(chief).atb = 0;
            battle.fill_gauges(&mut Vec::new());
            battle.combatant(chief).unwrap().atb
        };

        let together = gain(&mut battle);
        battle.knock_out(CombatantId(2), &mut Vec::new());
        let alone = gain(&mut battle);

        assert_eq!(alone, together / 2);
    }

    #[test]
    fn an_escape_s_clock_runs_while_the_battle_stands_still_and_is_recorded() {
        let mut elemental = fighter("elemental");
        elemental.escape_offer = Some(crate::setup::EscapeOffer {
            at_hp_percent: 70,
            seconds: 2,
            message: "battle-run".to_owned(),
        });
        let setup = catalog_setup(vec![fighter("hero")], vec![elemental]);
        let mut battle = Battle::new(setup, 3, PartyControl::Player).unwrap();
        battle.combatant_mut(CombatantId(1)).hp = 200;
        battle.offer_escape(CombatantId(1), &mut Vec::new());
        let tick = battle.tick();

        // 2 s are 20 ticks of its own clock; the battle does not move.
        let mut closed = false;
        for _ in 0..20 {
            closed |= battle.wait_tick().contains(&BattleEvent::EscapeClosed);
        }
        assert!(closed);
        assert_eq!(battle.tick(), tick);
        assert_eq!(battle.escape(), Err(CommandError::NoEscape));
        assert!(battle.wait_tick().is_empty(), "nothing without an offer");

        // Recorded, so a replay runs the same clock.
        let waited = battle
            .record()
            .inputs
            .iter()
            .filter(|i| i.input == PlayerInput::WaitTick)
            .count();
        assert_eq!(waited, 20);
    }

    #[test]
    fn a_close_range_blow_cannot_reach_a_flying_foe() {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("harpy")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let slash = battle.actions[&ActionId::new("slash")].clone();
        let fire = battle.actions[&ActionId::new("fire")].clone();
        let harpy = CombatantId(1);
        assert!(battle.is_eligible(HERO, &slash, harpy));

        battle.apply_status(harpy, StatusKind::Flight, Some(1200), &mut Vec::new());

        assert!(!battle.is_eligible(HERO, &slash, harpy));
        assert!(
            battle.is_eligible(HERO, &fire, harpy),
            "spells still reach it"
        );
    }

    #[test]
    fn a_sweep_strikes_as_many_different_foes_as_its_hits() {
        let setup = catalog_setup(
            vec![fighter("hero")],
            vec![fighter("a"), fighter("b"), fighter("c")],
        );
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let sweep = battle.actions[&ActionId::new("sweep")].clone();

        let targets = battle.resolve_targets(HERO, &sweep, None);

        assert_eq!(targets.len(), 2);
        assert_ne!(targets[0], targets[1]);
    }

    #[test]
    fn paralysis_empties_the_gauge_and_makes_actions_fail_often() {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let wolf = CombatantId(1);
        battle.combatant_mut(wolf).atb = 5_000;

        battle.apply_status(wolf, StatusKind::Paralyze, Some(60_000), &mut Vec::new());
        assert_eq!(battle.combatant(wolf).unwrap().atb, 0);

        let mut failed = 0;
        let mut acted = 0;
        while acted < 40 {
            for event in battle.step() {
                match event {
                    BattleEvent::ActionFailed {
                        actor,
                        reason: FailReason::Paralyzed,
                        ..
                    } if actor == wolf => failed += 1,
                    BattleEvent::ActionStarted { actor, .. } if actor == wolf => acted += 1,
                    _ => {}
                }
            }
            if battle.outcome().is_some() {
                break;
            }
        }
        // Vitality 15: 70% − 3% = 67% of the tries fail.
        let tries = failed + acted;
        assert!(
            (55..=80).contains(&(failed * 100 / tries)),
            "{failed}/{tries}"
        );
    }

    #[test]
    fn a_strike_with_a_second_effect_paralyzes_whom_it_hits() {
        let wolf = with_rule(
            "wolf",
            Condition::Always,
            "jolt",
            TargetPick::RandomOpponent,
        );
        let setup = catalog_setup(vec![fighter("hero")], vec![wolf]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();

        let events = run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::StatusApplied { target, status: StatusKind::Paralyze } if *target == HERO),
        );

        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::Damaged { target, .. } if *target == HERO
        )));
    }

    #[test]
    fn a_guest_uses_its_own_items_and_leaves_the_party_bag_alone() {
        let mut guest = fighter("guard");
        guest.guest = true;
        guest.hp = Some(30);
        guest.items = BTreeMap::from([(ItemId::new("potion"), 1)]);
        guest.ai = Some(Ai::Script(AiProfile {
            phases: vec![AiPhase {
                from_hp_percent: 100,
                rules: vec![AiRule {
                    when: Condition::UserHpBelow { percent: 30 },
                    weight: 1,
                    act: AiAct::Item {
                        id: ItemId::new("potion"),
                    },
                    target: TargetPick::User,
                }],
            }],
        }));
        let setup = catalog_setup(vec![fighter("hero"), guest], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let guest = CombatantId(1);

        run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { actor, item: Some(_), .. } if *actor == guest),
        );

        assert_eq!(battle.inventory()[&ItemId::new("potion")], 2);
        assert_eq!(
            battle.combatant(guest).unwrap().items.as_ref().unwrap()[&ItemId::new("potion")],
            0
        );
    }

    #[test]
    fn a_monster_drinks_from_its_own_items_never_the_party_bag() {
        let mut brute = fighter("brute");
        brute.hp = Some(30);
        brute.items = BTreeMap::from([(ItemId::new("potion"), 1)]);
        brute.ai = Some(Ai::Script(AiProfile {
            phases: vec![AiPhase {
                from_hp_percent: 100,
                rules: vec![AiRule {
                    when: Condition::UserHpBelow { percent: 30 },
                    weight: 1,
                    act: AiAct::Item {
                        id: ItemId::new("potion"),
                    },
                    target: TargetPick::User,
                }],
            }],
        }));
        let setup = catalog_setup(vec![fighter("hero")], vec![brute]);
        let mut battle = Battle::new(setup, 2, PartyControl::Player).unwrap();
        let brute = CombatantId(1);

        run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { actor, item: Some(_), .. } if *actor == brute),
        );
        battle.combatant_mut(brute).hp = 30;
        let (kind, _) = battle.decide(brute);

        assert_eq!(battle.inventory()[&ItemId::new("potion")], 2);
        assert_eq!(
            battle.combatant(brute).unwrap().items.as_ref().unwrap()[&ItemId::new("potion")],
            0
        );
        assert_eq!(kind, CommandKind::Attack);
    }

    /// A nimble thief that steals on every turn.
    /// Steals on every turn, and runs away once it holds something.
    fn thief() -> CombatantSetup {
        let mut thief = with_rule(
            "thief",
            Condition::Always,
            "steal",
            TargetPick::RandomOpponent,
        );
        thief.stats.attributes.dexterity = 200;
        thief.stats.level = 60;
        thief.actions.push(ActionId::new("run-away"));
        if let Some(Ai::Script(ai)) = thief.ai.as_mut() {
            ai.phases[0].rules.truncate(1);
            ai.phases[0].rules.insert(
                0,
                AiRule {
                    when: Condition::HoldsLoot,
                    weight: 1,
                    act: AiAct::Action {
                        id: ActionId::new("run-away"),
                    },
                    target: TargetPick::User,
                },
            );
        }
        thief
    }

    #[test]
    fn a_thief_announces_its_run_away_and_leaves_with_the_item() {
        let setup = catalog_setup(vec![fighter("hero")], vec![thief()]);
        let mut battle = Battle::new(setup, 4, PartyControl::Player).unwrap();
        let thief = CombatantId(1);

        let events = run_until(&mut battle, |e| matches!(e, BattleEvent::Stole { .. }));
        assert!(events.contains(&BattleEvent::Stole {
            actor: thief,
            target: HERO,
            item: ItemId::new("potion"),
        }));
        assert_eq!(battle.inventory()[&ItemId::new("potion")], 1);
        battle.step();
        assert!(matches!(
            battle.announced_intent(thief).map(|intent| intent.command),
            Some(IntentCommand::Action { id }) if id.as_str() == "run-away"
        ));

        run_until(&mut battle, |e| {
            *e == BattleEvent::Fled { combatant: thief }
        });

        assert!(battle.combatant(thief).unwrap().has_fled());
        assert_eq!(battle.fled_enemies(), [0]);
        assert_eq!(
            battle.outcome(),
            Some(Outcome::Victory),
            "nobody left to fight"
        );
        assert_eq!(
            battle.inventory()[&ItemId::new("potion")],
            1,
            "gone with it"
        );
    }

    #[test]
    fn a_thief_knocked_out_before_fleeing_drops_what_it_stole() {
        let setup = catalog_setup(vec![fighter("hero")], vec![thief(), fighter("wolf")]);
        let mut battle = Battle::new(setup, 4, PartyControl::Player).unwrap();
        let thief = CombatantId(1);
        run_until(&mut battle, |e| matches!(e, BattleEvent::Stole { .. }));

        let mut events = Vec::new();
        battle.knock_out(thief, &mut events);

        assert!(events.contains(&BattleEvent::Recovered {
            combatant: thief,
            item: ItemId::new("potion"),
        }));
        assert_eq!(battle.inventory()[&ItemId::new("potion")], 2);
    }
}
