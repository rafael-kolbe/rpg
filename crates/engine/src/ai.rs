//! How engine-controlled combatants decide: a monster follows its script
//! ([`AiProfile`]), a hero its gambits ([`crate::gambit`]).
//!
//! An AI combatant decides as soon as its gauge starts charging, so the screen
//! can announce its target (its [`Intent`]); the choice is made again whenever
//! it can no longer be carried out (target knocked out, MP gone) and runs when
//! the gauge fills. To decide, the active phase is chosen by its HP, then its
//! rules are read in order:
//! 1. the first rule with a condition (anything but `always`) that holds and
//!    can be carried out wins;
//! 2. otherwise one `always` rule is drawn at random, by weight;
//! 3. if nothing applies, it attacks a random opponent.
//!
//! A hero with gambits takes the first one that finds a worthwhile target,
//! or attacks the foe it hurts the most.

use serde::{Deserialize, Serialize};

use crate::action::{ActionDef, Effect, TargetRule};
use crate::battle::{Battle, CommandKind};
use crate::combatant::{Combatant, TurnState};
use crate::gambit::Gambit;
use crate::ids::{ActionId, CombatantId, ItemId, Side};
use crate::status::StatusKind;

/// How an engine-controlled combatant chooses its actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Ai {
    /// A monster's script: phases of rules, some drawn at random.
    Script(AiProfile),
    /// A hero's gambits, in priority order.
    Gambits(Vec<Gambit>),
}

/// A monster's script.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiProfile {
    /// Behavior by HP range. The first phase starts at 100%; each next one
    /// takes over when HP drops to its `fromHpPercent` (bosses changing
    /// tactics).
    pub phases: Vec<AiPhase>,
}

/// The rules used while HP is at or below `from_hp_percent`.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiPhase {
    /// HP percentage at which this phase starts.
    pub from_hp_percent: u8,
    /// Rules, in priority order.
    pub rules: Vec<AiRule>,
}

/// One possible choice of an AI.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiRule {
    /// When the rule applies.
    #[serde(default)]
    pub when: Condition,
    /// Relative chance among `always` rules.
    #[serde(default = "default_weight")]
    pub weight: u16,
    /// What it does.
    pub act: AiAct,
    /// Who it aims at (ignored for actions that hit a whole side or the user).
    #[serde(default)]
    pub target: TargetPick,
}

fn default_weight() -> u16 {
    1
}

/// When an AI rule applies.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Condition {
    /// Always (drawn by weight).
    #[default]
    Always,
    /// The combatant's own HP is below a percentage.
    UserHpBelow {
        /// Threshold, in percent.
        percent: u8,
    },
    /// Some ally (the user included) has HP below a percentage.
    AllyHpBelow {
        /// Threshold, in percent.
        percent: u8,
    },
    /// Some ally is knocked out.
    AllyKnockedOut,
    /// Some opponent has the status.
    OpponentHasStatus {
        /// The status.
        status: StatusKind,
    },
    /// The combatant itself does not have the status (renewing Cover).
    UserLacksStatus {
        /// The status.
        status: StatusKind,
    },
    /// An ally with this name fell to the other side (not devoured). Read
    /// again the moment an ally falls: the reaction can be its next action.
    AllyNamedFell {
        /// Fluent message id of the name.
        name: String,
    },
    /// Every ally with this name (at least one) is knocked out. Read again
    /// the moment an ally falls.
    AlliesNamedAllDown {
        /// Fluent message id of the name.
        name: String,
    },
    /// Once every few of its own actions: after the rule's action (and at
    /// the start), it waits a random `min..=max` actions, counting the one
    /// that uses it, before the rule holds again.
    EveryFewActions {
        /// Fewest actions in a cycle.
        min: u8,
        /// Most actions in a cycle.
        max: u8,
    },
    /// Its very first action in the battle, on a `percent` chance drawn as
    /// it enters (a foe that often, never always, opens with its trick).
    Opening {
        /// Chance, in percent.
        percent: u8,
    },
    /// No other ally stands: the combatant fights alone.
    Alone,
    /// An escape from this battle was offered and the party stayed.
    EscapeTurnedDown,
    /// It holds something it stole (time to run away with it).
    HoldsLoot,
    /// It used the rule's action fewer than `times` times in this battle
    /// (1: once per battle).
    UsedFewerThan {
        /// Uses allowed.
        times: u8,
    },
    /// It has the status.
    UserHasStatus {
        /// The status.
        status: StatusKind,
    },
    /// It has been without the status for at least `actions` of its own
    /// actions (a barrier renewed some turns after it fades). Holds from
    /// the start.
    LacksStatusFor {
        /// The status.
        status: StatusKind,
        /// Own actions without it.
        actions: u8,
    },
    /// Every condition holds (a boss's sweep: alone, and its cycle is due).
    AllOf {
        /// The conditions.
        conditions: Vec<Condition>,
    },
}

impl Condition {
    /// The condition and every condition nested in it.
    pub(crate) fn parts(&self) -> Vec<&Condition> {
        match self {
            Self::AllOf { conditions } => std::iter::once(self)
                .chain(conditions.iter().flat_map(Condition::parts))
                .collect(),
            _ => vec![self],
        }
    }
}

/// How long an [`Condition::EveryFewActions`] rule still waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wait {
    /// Own actions left before the rule holds.
    pub(crate) left: u8,
    /// The rule's range, to draw the next wait.
    pub(crate) min: u8,
    /// The rule's range, to draw the next wait.
    pub(crate) max: u8,
}

/// What an AI rule does.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum AiAct {
    /// The basic attack.
    Attack,
    /// A known spell or technic.
    Action {
        /// The action.
        id: ActionId,
    },
    /// An item: from the party's bag for a hero, from its own items for a
    /// monster.
    Item {
        /// The item.
        id: ItemId,
    },
}

impl AiAct {
    /// The command it gives.
    pub(crate) fn command(&self) -> CommandKind {
        match self {
            Self::Attack => CommandKind::Attack,
            Self::Action { id } => CommandKind::Action { id: id.clone() },
            Self::Item { id } => CommandKind::Item { id: id.clone() },
        }
    }
}

/// Who an AI rule aims at.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum TargetPick {
    /// A random standing opponent.
    #[default]
    RandomOpponent,
    /// The standing opponent with the lowest HP percentage.
    LowestHpOpponent,
    /// A standing opponent with the status.
    OpponentWithStatus {
        /// The status.
        status: StatusKind,
    },
    /// The combatant itself.
    User,
    /// A random standing ally.
    RandomAlly,
    /// The standing ally with the lowest HP percentage.
    LowestHpAlly,
    /// A knocked-out ally (for revival).
    KnockedOutAlly,
    /// A standing ally (never the user) with this display name: a Lich
    /// devouring its Zombie, never its other servants.
    AllyNamed {
        /// Fluent message id of the name (e.g. `monster-zombie`).
        name: String,
    },
    /// A knocked-out ally with this display name.
    KnockedOutAllyNamed {
        /// Fluent message id of the name.
        name: String,
    },
}

/// What an engine-controlled combatant will do when its gauge fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Intent {
    pub(crate) kind: CommandKind,
    pub(crate) target: Option<CombatantId>,
}

/// What an engine-controlled combatant announces while its gauge charges:
/// the action and who it will hit.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncedIntent {
    /// The command it will use.
    pub command: IntentCommand,
    /// Who it will hit.
    pub target: IntentTarget,
}

/// The command of an [`AnnouncedIntent`]. Attack is announced as the action
/// it performs, so the screen names it like any other action.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum IntentCommand {
    /// An action: the basic attack, a spell or a technic.
    Action {
        /// Which.
        id: ActionId,
    },
    /// An item from the inventory.
    Item {
        /// Which.
        id: ItemId,
    },
}

/// Who an announced action will hit.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum IntentTarget {
    /// One combatant.
    One {
        /// Who.
        target: CombatantId,
    },
    /// Everyone standing on a side.
    Side {
        /// Which side.
        side: Side,
    },
    /// The combatant itself.
    User,
}

/// How likely a foe fighting from afar is picked while a close-range ally
/// of it stands, against 100 for the others.
const RANGED_WEIGHT: u64 = 60;
/// A Camouflage never makes it less than this likely, percent.
const MIN_CAMOUFLAGE: u16 = 20;

impl Battle {
    /// Keeps the intent of an engine-controlled combatant current: decided
    /// when it starts charging, decided again once it cannot be carried out.
    pub(crate) fn refresh_intent(&mut self, actor: CombatantId) {
        let index = usize::from(actor.0);
        let valid = self.combatants[index]
            .intent
            .as_ref()
            .is_some_and(|intent| self.can_perform(actor, &intent.kind, intent.target));
        if !valid {
            let (kind, target) = self.decide(actor);
            self.combatants[index].intent = Some(Intent { kind, target });
        }
    }

    /// What `id` will do on its coming turn and to whom: the AI's intent or
    /// the player's command. `None` while it has neither (nothing chosen yet,
    /// knocked out, acting).
    #[must_use]
    pub fn announced_intent(&self, id: CombatantId) -> Option<AnnouncedIntent> {
        let combatant = self.combatant(id)?;
        let intent = combatant.intent.as_ref()?;
        let (action, item) = self.action_of(id, &intent.kind);
        let target = match self.def_of(id, &action)?.target {
            TargetRule::SingleEnemy | TargetRule::SingleAlly | TargetRule::OtherAlly => {
                IntentTarget::One {
                    target: intent.target?,
                }
            }
            TargetRule::AllEnemies | TargetRule::RandomEnemies => IntentTarget::Side {
                side: combatant.side.opponent(),
            },
            TargetRule::AllAllies => IntentTarget::Side {
                side: combatant.side,
            },
            TargetRule::User => IntentTarget::User,
        };
        let command = match item {
            Some(id) => IntentCommand::Item { id },
            None => IntentCommand::Action { id: action },
        };
        Some(AnnouncedIntent { command, target })
    }

    /// Chooses a command for an engine-controlled combatant.
    pub(crate) fn decide(&mut self, actor: CombatantId) -> (CommandKind, Option<CombatantId>) {
        let combatant = &self.combatants[usize::from(actor.0)];
        let hp_percent = combatant.hp_percent();
        let phase = match &combatant.ai {
            Some(Ai::Script(profile)) => profile
                .phases
                .iter()
                .rev()
                .find(|phase| hp_percent <= u16::from(phase.from_hp_percent))
                .cloned(),
            Some(Ai::Gambits(gambits)) => {
                let choice = self.follow_gambits(actor, gambits).or_else(|| {
                    self.best_attack(actor)
                        .map(|target| (CommandKind::Attack, Some(target)))
                });
                return choice.unwrap_or_else(|| self.basic_attack(actor));
            }
            None => None,
        };

        let mut always = Vec::new();
        for rule in phase.iter().flat_map(|phase| &phase.rules) {
            let Some((kind, def)) = self.ready(actor, rule) else {
                continue;
            };
            if self.already_on_itself(actor, &rule.target, &def) {
                continue;
            }

            if rule.when == Condition::Always {
                always.push((rule.weight, kind, rule.target.clone(), def));
            } else {
                let target = self.pick(actor, &rule.target, &def);
                return (kind, target);
            }
        }

        let total: u64 = always.iter().map(|(weight, ..)| u64::from(*weight)).sum();
        if total > 0 {
            let mut roll = self.rng.below(total);
            for (weight, kind, pick, def) in always {
                if roll < u64::from(weight) {
                    let target = self.pick(actor, &pick, &def);
                    return (kind, target);
                }
                roll -= u64::from(weight);
            }
        }

        self.basic_attack(actor)
    }

    /// What `rule` would do now: its command and action, when its condition
    /// holds, the actor can carry it out and it reaches someone.
    fn ready(&self, actor: CombatantId, rule: &AiRule) -> Option<(CommandKind, ActionDef)> {
        if !self.holds(actor, &rule.when, &rule.act) {
            return None;
        }
        let kind = rule.act.command();
        let (action, _) = self.resolve_command(actor, &kind).ok()?;
        let def = self.def_of(actor, &action)?;
        if self.check_usable(actor, def).is_err() || !self.reaches_anyone(actor, &rule.target, def)
        {
            return None;
        }
        Some((kind, def.clone()))
    }

    /// Whether the rule would put on its user a status the user still has
    /// (a Flight still flying): the script moves on to its next rule.
    fn already_on_itself(&self, actor: CombatantId, pick: &TargetPick, def: &ActionDef) -> bool {
        let on_itself = matches!(pick, TargetPick::User) || def.target == TargetRule::User;
        let Effect::ApplyStatus { status, .. } = def.effect else {
            return false;
        };
        on_itself && self.combatants[usize::from(actor.0)].has_status(status)
    }

    /// Starts the waits of every `EveryFewActions` rule of the scripts and
    /// draws their `Opening` rules.
    pub(crate) fn start_waits(&mut self) {
        for index in 0..self.combatants.len() {
            self.start_waits_of(self.combatants[index].id);
        }
    }

    /// Starts the waits of one combatant's `EveryFewActions` rules and draws
    /// its `Opening` rules (at the start, or as it enters the battle).
    pub(crate) fn start_waits_of(&mut self, id: CombatantId) {
        let index = usize::from(id.0);
        let Some(Ai::Script(profile)) = self.combatants[index].ai.clone() else {
            return;
        };
        for rule in profile.phases.iter().flat_map(|phase| &phase.rules) {
            for condition in rule.when.parts() {
                if let Condition::LacksStatusFor { status, actions } = *condition {
                    self.combatants[index].without.insert(status, actions);
                }
                if let Condition::Opening { percent } = *condition
                    && self.rng.chance_percent(percent)
                {
                    let (action, _) = self.action_of(id, &rule.act.command());
                    self.combatants[index].opens_with.insert(action);
                }
                if let Condition::EveryFewActions { min, max } = *condition {
                    let (action, _) = self.action_of(id, &rule.act.command());
                    let left = self.draw_wait(min, max);
                    self.combatants[index]
                        .waits
                        .insert(action, Wait { left, min, max });
                }
            }
        }
    }

    /// When `fallen` is knocked out, every scripted ally still charging reads
    /// its rules about fallen allies again: a reaction becomes its next
    /// action at once (a Lich devouring the last Zombie standing).
    pub(crate) fn react_to_fall(&mut self, fallen: CombatantId) {
        let side = self.combatants[usize::from(fallen.0)].side;
        let watchers: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| {
                c.side == side
                    && c.id != fallen
                    && c.state == TurnState::Charging
                    && !c.is_out()
                    && matches!(c.ai, Some(Ai::Script(_)))
            })
            .map(|c| c.id)
            .collect();
        for actor in watchers {
            if let Some((kind, target)) = self.reaction(actor) {
                self.combatant_mut(actor).intent = Some(Intent { kind, target });
            }
        }
    }

    /// The first rule about fallen allies that holds and can be carried out.
    fn reaction(&mut self, actor: CombatantId) -> Option<(CommandKind, Option<CombatantId>)> {
        let Some(Ai::Script(profile)) = self.combatants[usize::from(actor.0)].ai.clone() else {
            return None;
        };
        let hp_percent = self.combatants[usize::from(actor.0)].hp_percent();
        let phase = profile
            .phases
            .iter()
            .rev()
            .find(|phase| hp_percent <= u16::from(phase.from_hp_percent))?;
        for rule in &phase.rules {
            let about_the_fallen = rule.when.parts().into_iter().any(|condition| {
                matches!(
                    condition,
                    Condition::AllyNamedFell { .. } | Condition::AlliesNamedAllDown { .. }
                )
            });
            if !about_the_fallen {
                continue;
            }
            let Some((kind, def)) = self.ready(actor, rule) else {
                continue;
            };
            let target = self.pick(actor, &rule.target, &def);
            return Some((kind, target));
        }
        None
    }

    /// Counts one action of `actor`: every wait goes down; the action just
    /// used starts its wait over and is marked used.
    pub(crate) fn count_action(&mut self, actor: CombatantId, action: &ActionId) {
        let index = usize::from(actor.0);
        let combatant = &mut self.combatants[index];
        *combatant.used.entry(action.clone()).or_insert(0) += 1;
        let held: Vec<StatusKind> = combatant.statuses.iter().map(|s| s.kind).collect();
        for (status, without) in &mut combatant.without {
            *without = if held.contains(status) {
                0
            } else {
                without.saturating_add(1)
            };
        }
        for wait in self.combatants[index].waits.values_mut() {
            wait.left = wait.left.saturating_sub(1);
        }
        if let Some(&Wait { min, max, .. }) = self.combatants[index].waits.get(action) {
            let left = self.draw_wait(min, max);
            self.combatants[index]
                .waits
                .insert(action.clone(), Wait { left, min, max });
        }
    }

    /// Actions left in a fresh cycle of `min..=max` actions, the one that
    /// uses the rule included.
    fn draw_wait(&mut self, min: u8, max: u8) -> u8 {
        let span = u64::from(max.saturating_sub(min)) + 1;
        let drawn = u64::from(min) + self.rng.below(span);
        u8::try_from(drawn).unwrap_or(u8::MAX).saturating_sub(1)
    }

    /// The basic attack on a random opponent.
    pub(crate) fn basic_attack(
        &mut self,
        actor: CombatantId,
    ) -> (CommandKind, Option<CombatantId>) {
        let attack = self.combatants[usize::from(actor.0)].attack.clone();
        let def = self
            .def_of(actor, &attack)
            .cloned()
            .unwrap_or_else(|| self.actions[&attack].clone());
        let target = self.pick(actor, &TargetPick::RandomOpponent, &def);
        (CommandKind::Attack, target)
    }

    fn holds(&self, actor: CombatantId, condition: &Condition, act: &AiAct) -> bool {
        let me = &self.combatants[usize::from(actor.0)];
        let allies = || self.combatants.iter().filter(|c| c.side == me.side);
        let opponents = || {
            self.combatants
                .iter()
                .filter(|c| c.side != me.side && !c.is_out())
        };
        match condition {
            Condition::Always => true,
            Condition::UserHpBelow { percent } => me.hp_percent() < u16::from(*percent),
            Condition::AllyHpBelow { percent } => allies()
                .filter(|c| !c.is_out())
                .any(|c| c.hp_percent() < u16::from(*percent)),
            Condition::AllyKnockedOut => allies().any(|c| c.is_knocked_out() && !c.has_fled()),
            Condition::OpponentHasStatus { status } => opponents().any(|c| c.has_status(*status)),
            Condition::UserLacksStatus { status } => !me.has_status(*status),
            Condition::AllyNamedFell { name } => allies()
                .any(|c| c.id != actor && &c.name == name && c.is_knocked_out() && !c.devoured),
            Condition::AlliesNamedAllDown { name } => {
                let mut named = allies()
                    .filter(|c| c.id != actor && &c.name == name)
                    .peekable();
                named.peek().is_some() && named.all(Combatant::is_knocked_out)
            }
            Condition::EveryFewActions { .. } => {
                let (action, _) = self.action_of(actor, &act.command());
                me.waits.get(&action).is_some_and(|wait| wait.left == 0)
            }
            Condition::Opening { .. } => {
                let (action, _) = self.action_of(actor, &act.command());
                me.used.is_empty() && me.opens_with.contains(&action)
            }
            Condition::Alone => !allies().any(|c| c.id != actor && !c.is_out()),
            Condition::EscapeTurnedDown => self.escape_turned_down,
            Condition::HoldsLoot => !me.stolen.is_empty(),
            Condition::UsedFewerThan { times } => {
                let (action, _) = self.action_of(actor, &act.command());
                me.used.get(&action).copied().unwrap_or(0) < *times
            }
            Condition::UserHasStatus { status } => me.has_status(*status),
            Condition::LacksStatusFor { status, actions } => {
                !me.has_status(*status) && me.without.get(status).copied().unwrap_or(0) >= *actions
            }
            Condition::AllOf { conditions } => conditions
                .iter()
                .all(|condition| self.holds(actor, condition, act)),
        }
    }

    /// Whether the rule's action would reach anyone: its pick finds a target,
    /// or (for a whole side or the user) someone is eligible.
    fn reaches_anyone(&self, actor: CombatantId, pick: &TargetPick, def: &ActionDef) -> bool {
        if def.target.needs_target() {
            !self.candidates(actor, pick, def).is_empty()
        } else {
            self.combatants
                .iter()
                .any(|c| self.is_eligible(actor, def, c.id))
        }
    }

    /// Eligible targets for a pick, best first for the "lowest HP" picks.
    fn candidates(
        &self,
        actor: CombatantId,
        pick: &TargetPick,
        def: &ActionDef,
    ) -> Vec<CombatantId> {
        let mut eligible: Vec<&Combatant> = self
            .combatants
            .iter()
            .filter(|c| self.is_eligible(actor, def, c.id))
            .collect();
        match pick {
            TargetPick::User => eligible.retain(|c| c.id == actor),
            TargetPick::OpponentWithStatus { status } => eligible.retain(|c| c.has_status(*status)),
            TargetPick::AllyNamed { name } | TargetPick::KnockedOutAllyNamed { name } => {
                eligible.retain(|c| c.id != actor && &c.name == name);
            }
            TargetPick::LowestHpOpponent | TargetPick::LowestHpAlly => {
                eligible.sort_by_key(|c| (c.hp_percent(), c.id));
            }
            TargetPick::RandomOpponent | TargetPick::RandomAlly | TargetPick::KnockedOutAlly => {}
        }
        eligible.into_iter().map(|c| c.id).collect()
    }

    fn pick(
        &mut self,
        actor: CombatantId,
        pick: &TargetPick,
        def: &ActionDef,
    ) -> Option<CombatantId> {
        if !def.target.needs_target() {
            return None;
        }
        let candidates = self.candidates(actor, pick, def);
        match pick {
            TargetPick::LowestHpOpponent | TargetPick::LowestHpAlly | TargetPick::User => {
                candidates.first().copied()
            }
            TargetPick::RandomOpponent => self.weighted_pick(&candidates),
            _ => self.rng.pick(&candidates),
        }
    }

    /// A foe drawn by how easy it is to pick: one fighting from afar weighs
    /// less while a close-range ally of it stands, a camouflaged one less
    /// still (never below 20% of the usual).
    fn weighted_pick(&mut self, candidates: &[CombatantId]) -> Option<CombatantId> {
        let weights: Vec<u64> = candidates
            .iter()
            .map(|&id| {
                let c = &self.combatants[usize::from(id.0)];
                let shielded = c.ranged
                    && self
                        .combatants
                        .iter()
                        .any(|o| o.side == c.side && !o.ranged && !o.is_out());
                let mut weight: u64 = if shielded { RANGED_WEIGHT } else { 100 };
                if c.has_status(StatusKind::Camouflage) {
                    let percent = u64::from(c.potency(StatusKind::Camouflage).max(MIN_CAMOUFLAGE));
                    weight = weight * percent / 100;
                }
                weight.max(1)
            })
            .collect();
        let total: u64 = weights.iter().sum();
        if total == 0 {
            return None;
        }
        let mut roll = self.rng.below(total);
        for (index, weight) in weights.iter().enumerate() {
            if roll < *weight {
                return candidates.get(index).copied();
            }
            roll -= weight;
        }
        candidates.last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PartyControl;
    use crate::event::BattleEvent;
    use crate::test_support::{catalog_setup, fighter};

    fn mage_with(rules: Vec<AiRule>) -> crate::setup::CombatantSetup {
        let mut mage = fighter("mage");
        mage.ai = Some(Ai::Script(AiProfile {
            phases: vec![AiPhase {
                from_hp_percent: 100,
                rules,
            }],
        }));
        mage
    }

    fn rule(when: Condition, act: AiAct, target: TargetPick) -> AiRule {
        AiRule {
            when,
            weight: 1,
            act,
            target,
        }
    }

    #[test]
    fn an_enemy_announces_its_action_and_target_while_charging_and_does_it() {
        let setup = catalog_setup(vec![fighter("a"), fighter("b")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        let wolf = CombatantId(2);

        battle.step();
        let Some(AnnouncedIntent {
            command: IntentCommand::Action { id: announced },
            target: IntentTarget::One { target },
        }) = battle.announced_intent(wolf)
        else {
            panic!("the wolf announces no action on a single target");
        };
        let events = crate::test_support::run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { actor, .. } if *actor == wolf),
        );

        assert!(events.iter().any(|e| matches!(
            e,
            BattleEvent::ActionStarted { actor, action, targets, .. }
                if *actor == wolf && *action == announced && *targets == vec![target]
        )));
    }

    #[test]
    fn a_knocked_out_target_makes_the_enemy_choose_again() {
        let setup = catalog_setup(vec![fighter("a"), fighter("b")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        let wolf = CombatantId(2);
        battle.step();
        let Some(IntentTarget::One { target }) = battle.announced_intent(wolf).map(|i| i.target)
        else {
            panic!("the wolf announces no single target");
        };

        battle.knock_out(target, &mut Vec::new());
        battle.step();

        let other = CombatantId(1 - target.0);
        assert_eq!(
            battle.announced_intent(wolf).map(|i| i.target),
            Some(IntentTarget::One { target: other })
        );
    }

    #[test]
    fn heroes_the_player_controls_announce_nothing() {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();

        battle.step();

        assert_eq!(battle.announced_intent(CombatantId(0)), None);
    }

    #[test]
    fn a_conditional_rule_that_holds_wins_over_always_rules() {
        let enemy = mage_with(vec![
            rule(Condition::Always, AiAct::Attack, TargetPick::RandomOpponent),
            rule(
                Condition::UserHpBelow { percent: 50 },
                AiAct::Action {
                    id: ActionId::new("cure"),
                },
                TargetPick::User,
            ),
        ]);
        let setup = catalog_setup(vec![fighter("hero")], vec![enemy]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        let me = CombatantId(1);
        battle.combatant_mut(me).hp = 100;

        let (kind, target) = battle.decide(me);

        assert_eq!(
            kind,
            CommandKind::Action {
                id: ActionId::new("cure")
            }
        );
        assert_eq!(target, Some(me));
    }

    #[test]
    fn rules_it_cannot_afford_are_skipped() {
        let enemy = mage_with(vec![rule(
            Condition::Always,
            AiAct::Action {
                id: ActionId::new("fire"),
            },
            TargetPick::RandomOpponent,
        )]);
        let setup = catalog_setup(vec![fighter("hero")], vec![enemy]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        battle.combatant_mut(CombatantId(1)).mp = 0;

        let (kind, target) = battle.decide(CombatantId(1));

        assert_eq!(kind, CommandKind::Attack);
        assert_eq!(target, Some(CombatantId(0)));
    }

    #[test]
    fn a_buff_on_itself_it_still_has_is_skipped_for_the_next_rule() {
        let mut enemy = mage_with(vec![
            rule(
                Condition::UserLacksStatus {
                    status: StatusKind::Slow,
                },
                AiAct::Action {
                    id: ActionId::new("haste"),
                },
                TargetPick::User,
            ),
            rule(
                Condition::UserLacksStatus {
                    status: StatusKind::Slow,
                },
                AiAct::Action {
                    id: ActionId::new("fire"),
                },
                TargetPick::RandomOpponent,
            ),
        ]);
        enemy.actions.push(ActionId::new("haste"));
        let setup = catalog_setup(vec![fighter("hero")], vec![enemy]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        let mage = CombatantId(1);
        let haste = CommandKind::Action {
            id: ActionId::new("haste"),
        };
        assert_eq!(battle.decide(mage).0, haste);

        battle
            .combatant_mut(mage)
            .statuses
            .push(crate::status::ActiveStatus::new(
                StatusKind::Haste,
                Some(300),
            ));

        assert_eq!(
            battle.decide(mage).0,
            CommandKind::Action {
                id: ActionId::new("fire")
            }
        );
    }

    #[test]
    fn an_opening_rule_comes_up_on_its_chance_and_only_as_the_first_action() {
        let fire = AiAct::Action {
            id: ActionId::new("fire"),
        };
        let mut opened = 0;
        for seed in 0..200 {
            let mage = mage_with(vec![
                rule(
                    Condition::Opening { percent: 50 },
                    fire.clone(),
                    TargetPick::RandomOpponent,
                ),
                rule(Condition::Always, AiAct::Attack, TargetPick::RandomOpponent),
            ]);
            let setup = catalog_setup(vec![fighter("hero")], vec![mage]);
            let mut battle = Battle::new(setup, seed, PartyControl::Player).unwrap();
            let mage = CombatantId(1);
            let first = battle.decide(mage).0;
            if first == fire.command() {
                opened += 1;
                battle.count_action(mage, &ActionId::new("fire"));
            } else {
                battle.count_action(mage, &ActionId::new("attack"));
            }
            assert_eq!(battle.decide(mage).0, CommandKind::Attack);
        }
        assert!((70..=130).contains(&opened), "{opened} of 200");
    }

    #[test]
    fn a_ready_every_few_actions_rule_never_splits_devour_from_raise() {
        let action = |id: &str| AiAct::Action {
            id: ActionId::new(id),
        };
        let zombie = |pick: fn(String) -> TargetPick| pick("zombie".to_owned());
        let mut lich = mage_with(vec![
            rule(
                Condition::UserHpBelow { percent: 50 },
                action("devour"),
                zombie(|name| TargetPick::AllyNamed { name }),
            ),
            rule(
                Condition::UserHpBelow { percent: 50 },
                action("raise"),
                zombie(|name| TargetPick::KnockedOutAllyNamed { name }),
            ),
            rule(
                Condition::EveryFewActions { min: 1, max: 1 },
                action("fire"),
                TargetPick::RandomOpponent,
            ),
        ]);
        lich.actions
            .extend([ActionId::new("devour"), ActionId::new("raise")]);
        lich.hp = Some(100);
        let setup = catalog_setup(vec![fighter("hero")], vec![lich, fighter("zombie")]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        let (lich, zombie) = (CombatantId(1), CombatantId(2));

        assert_eq!(
            battle.decide(lich),
            (action("devour").command(), Some(zombie))
        );
        battle.knock_out(zombie, &mut Vec::new());
        battle.count_action(lich, &ActionId::new("devour"));

        assert_eq!(battle.decide(lich), (action("raise").command(), None));
        // Raised as another creature; then the waiting rule gets its turn.
        let raised = battle.combatant_mut(zombie);
        raised.hp = 300;
        raised.name = "skeleton".to_owned();
        battle.count_action(lich, &ActionId::new("raise"));
        assert_eq!(battle.decide(lich).0, action("fire").command());
    }

    /// A lich with two zombies: raises them all once none stands, devours
    /// the other when one falls to the heroes, attacks otherwise.
    fn lich_and_zombies() -> Battle {
        let zombie = || "zombie".to_owned();
        let action = |id: &str| AiAct::Action {
            id: ActionId::new(id),
        };
        let mut lich = mage_with(vec![
            rule(
                Condition::AlliesNamedAllDown { name: zombie() },
                action("raise"),
                TargetPick::KnockedOutAllyNamed { name: zombie() },
            ),
            rule(
                Condition::AllyNamedFell { name: zombie() },
                action("devour"),
                TargetPick::AllyNamed { name: zombie() },
            ),
            rule(Condition::Always, AiAct::Attack, TargetPick::RandomOpponent),
        ]);
        lich.actions
            .extend([ActionId::new("devour"), ActionId::new("raise")]);
        let enemies = vec![lich, fighter("zombie"), fighter("zombie")];
        Battle::new(
            catalog_setup(vec![fighter("hero")], enemies),
            7,
            PartyControl::Player,
        )
        .unwrap()
    }

    fn intent_of(battle: &Battle, id: CombatantId) -> Option<(CommandKind, Option<CombatantId>)> {
        let intent = battle.combatants[usize::from(id.0)].intent.as_ref()?;
        Some((intent.kind.clone(), intent.target))
    }

    #[test]
    fn a_zombie_falling_makes_the_lich_devour_the_other_next() {
        let mut battle = lich_and_zombies();
        let devour = CommandKind::Action {
            id: ActionId::new("devour"),
        };

        battle.knock_out(CombatantId(2), &mut Vec::new());

        assert_eq!(
            intent_of(&battle, CombatantId(1)),
            Some((devour, Some(CombatantId(3))))
        );
    }

    #[test]
    fn a_devoured_zombie_is_no_cue_but_the_last_one_down_raises_them_all() {
        let mut battle = lich_and_zombies();
        let before = intent_of(&battle, CombatantId(1));
        battle.combatant_mut(CombatantId(2)).devoured = true;
        battle.knock_out(CombatantId(2), &mut Vec::new());
        assert_eq!(intent_of(&battle, CombatantId(1)), before);

        battle.knock_out(CombatantId(3), &mut Vec::new());
        let raise = CommandKind::Action {
            id: ActionId::new("raise"),
        };
        assert_eq!(intent_of(&battle, CombatantId(1)), Some((raise, None)));

        let events = crate::test_support::run_until(
            &mut battle,
            |e| matches!(e, BattleEvent::ActionStarted { action, .. } if action.as_str() == "raise"),
        );
        let raised: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                BattleEvent::Revived { target, .. } => Some(*target),
                _ => None,
            })
            .collect();
        assert_eq!(raised, vec![CombatantId(2), CombatantId(3)]);
    }

    #[test]
    fn a_deeper_phase_takes_over_at_low_hp() {
        let mut boss = fighter("boss");
        boss.ai = Some(Ai::Script(AiProfile {
            phases: vec![
                AiPhase {
                    from_hp_percent: 100,
                    rules: vec![rule(
                        Condition::Always,
                        AiAct::Attack,
                        TargetPick::RandomOpponent,
                    )],
                },
                AiPhase {
                    from_hp_percent: 50,
                    rules: vec![rule(
                        Condition::Always,
                        AiAct::Action {
                            id: ActionId::new("fire"),
                        },
                        TargetPick::LowestHpOpponent,
                    )],
                },
            ],
        }));
        let setup = catalog_setup(vec![fighter("hero")], vec![boss]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        battle.combatant_mut(CombatantId(1)).hp = 150;

        let (kind, _) = battle.decide(CombatantId(1));

        assert_eq!(
            kind,
            CommandKind::Action {
                id: ActionId::new("fire")
            }
        );
    }

    #[test]
    fn an_all_of_rule_waits_for_every_part_a_sweep_only_once_alone() {
        let fire = AiAct::Action {
            id: ActionId::new("fire"),
        };
        let sweeper = mage_with(vec![rule(
            Condition::AllOf {
                conditions: vec![
                    Condition::Alone,
                    Condition::EveryFewActions { min: 1, max: 1 },
                ],
            },
            fire.clone(),
            TargetPick::RandomOpponent,
        )]);
        let setup = catalog_setup(vec![fighter("hero")], vec![sweeper, fighter("goblin")]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        let sweeper = CombatantId(1);

        assert_eq!(battle.decide(sweeper).0, CommandKind::Attack);
        let mut ignored = Vec::new();
        battle.knock_out(CombatantId(2), &mut ignored);

        assert_eq!(battle.decide(sweeper).0, fire.command());
    }

    #[test]
    fn a_shield_comes_back_only_some_turns_after_it_fades() {
        let cover = AiAct::Action {
            id: ActionId::new("cover"),
        };
        let mut guard = mage_with(vec![rule(
            Condition::LacksStatusFor {
                status: StatusKind::Cover,
                actions: 2,
            },
            cover.clone(),
            TargetPick::User,
        )]);
        guard.actions.push(ActionId::new("cover"));
        let setup = catalog_setup(vec![fighter("hero")], vec![guard]);
        let mut battle = Battle::new(setup, 5, PartyControl::Player).unwrap();
        let guard = CombatantId(1);
        let attack = ActionId::new("attack");
        assert_eq!(
            battle.decide(guard).0,
            cover.command(),
            "ready from the start"
        );

        battle.apply_status(guard, StatusKind::Cover, Some(600), &mut Vec::new());
        battle.count_action(guard, &attack);
        battle.combatant_mut(guard).remove_status(StatusKind::Cover);
        battle.count_action(guard, &attack);
        assert_eq!(
            battle.decide(guard).0,
            CommandKind::Attack,
            "one turn without it"
        );

        battle.count_action(guard, &attack);
        assert_eq!(battle.decide(guard).0, cover.command());
    }
}
