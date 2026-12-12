//! What a battle starts from, and the checks that reject a broken setup before
//! the first tick.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::action::{ActionCategory, ActionDef, Effect, ItemDef, TargetRule};
use crate::ai::{Ai, AiAct, AiProfile, Condition, TargetPick};
use crate::battle::PartyControl;
use crate::element::{Attunement, Element};
use crate::gambit::{Gambit, GambitSubject};
use crate::ids::{ActionId, ItemId, Side};
use crate::stats::Stats;
use crate::status::{Passive, StatusKind};

/// Largest number of combatants on one side (raids allow up to 8).
pub const MAX_PER_SIDE: usize = 8;

/// Everything needed to start a battle: who fights, and the definitions of
/// every action and item they may use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleSetup {
    /// Who fights, and how the battle opens.
    pub encounter: Encounter,
    /// Action definitions by id.
    pub actions: BTreeMap<ActionId, ActionDef>,
    /// Item definitions by id.
    pub items: BTreeMap<ItemId, ItemDef>,
}

/// The fighters of a battle and its opening. A sandbox scenario file is an
/// `Encounter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Encounter {
    /// Normal start or an ambush.
    #[serde(default)]
    pub opening: Opening,
    /// Items the party carries into the battle, by id.
    #[serde(default)]
    pub inventory: BTreeMap<ItemId, u16>,
    /// The player's side, in display order.
    pub party: Vec<CombatantSetup>,
    /// The monsters, in display order.
    pub enemies: Vec<CombatantSetup>,
    /// Creatures an enemy can raise a fallen ally into ([`Effect::Reanimate`])
    /// or call into the battle ([`Effect::Summon`]), by key.
    #[serde(default)]
    pub forms: BTreeMap<String, CombatantSetup>,
}

/// How a battle opens.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opening {
    /// ATB gauges start at a random 0–30%.
    #[default]
    Normal,
    /// The party ambushes: party gauges full, enemies at 0% and Distracted.
    PartyAmbush,
    /// The enemies ambush: enemy gauges full, party at 0% and Distracted.
    EnemyAmbush,
}

/// One combatant as it enters the battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CombatantSetup {
    /// Fluent message id of the display name (e.g. `monster-forest-wolf`).
    pub name: String,
    /// Level, HP, MP, attributes, equipment.
    pub stats: Stats,
    /// The action the Attack command performs (category `attack`).
    pub attack: ActionId,
    /// Spells and technics it knows (categories `magic` and `technic`).
    #[serde(default)]
    pub actions: Vec<ActionId>,
    /// The element it defends with (Neutral 1 by default).
    #[serde(default)]
    pub element: Attunement,
    /// Items carried for its own use: an enemy's (Grosk's one dose of Healing
    /// Pills) or a guest's. The party's own heroes share the encounter's
    /// `inventory` instead.
    #[serde(default)]
    pub items: BTreeMap<ItemId, u16>,
    /// Action categories that cannot hurt it (a Water Elemental shrugs off
    /// plain attacks: only technics and spells, made with mana, reach it).
    #[serde(default)]
    pub immune_to: Vec<ActionCategory>,
    /// What someone says in battle about this foe, once each (Rain warning
    /// that only mana hurts the Water Elemental).
    #[serde(default)]
    pub lines: Vec<FoeLine>,
    /// A moment the party may run from this foe: once its HP drops to
    /// `atHpPercent`, for `seconds` (the Water Elemental, too strong to beat
    /// for sure).
    #[serde(default)]
    pub escape_offer: Option<EscapeOffer>,
    /// Extra damage it deals with an element, in percent (a cape that
    /// strengthens lightning; a hero's gear sets it).
    #[serde(default)]
    pub element_boost: BTreeMap<Element, u8>,
    /// Statuses that never take hold.
    #[serde(default)]
    pub status_immunities: Vec<StatusKind>,
    /// Its body size: weapons hit each size differently.
    #[serde(default)]
    pub size: crate::size::Size,
    /// What kind of being it is: gear and skills strike harder at a race or
    /// ward against it. None in a written test battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<crate::race::Race>,
    /// What kind of foe it is ([`MonsterRank`]); a Miniboss or a Boss is
    /// firm ([`MonsterRank::is_sturdy`]).
    #[serde(default, skip_serializing_if = "MonsterRank::is_common")]
    pub rank: MonsterRank,
    /// Fights from afar (a bow, an elemental staff): while a close-range ally
    /// stands, foes pick it less often.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ranged: bool,
    /// Its own versions of actions (a hero's skills at their level and
    /// traits), used instead of the shared definition of the same id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skills: BTreeMap<ActionId, ActionDef>,
    /// Techniques it always has (a hero's mastery).
    #[serde(default)]
    pub passives: Vec<Passive>,
    /// Behavior when the engine controls it: a script (monsters) or gambits
    /// (heroes). Required for enemies, and for party members when the party
    /// is AI-controlled.
    #[serde(default)]
    pub ai: Option<Ai>,
    /// HP it enters with, when not full (a hero carrying damage from the
    /// previous battle). `1..=maxHp`.
    #[serde(default)]
    pub hp: Option<u32>,
    /// MP it enters with, when not full. `0..=maxMp`.
    #[serde(default)]
    pub mp: Option<u16>,
    /// Ticks left of a night at the inn ([`StatusKind::WellRested`]) it
    /// enters with, carried from the previous battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub well_rested: Option<u16>,
    /// A guest in the party: acts on its own `ai` even when the player
    /// commands the party.
    #[serde(default)]
    pub guest: bool,
    /// An enemy whose fall ends the battle: once every leader is knocked
    /// out, the enemies it commands fall with it.
    #[serde(default)]
    pub leader: bool,
}

impl CombatantSetup {
    /// Every status it never takes: its own immunities and its rank's
    /// ([`MonsterRank::status_immunities`]).
    #[must_use]
    pub fn all_status_immunities(&self) -> Vec<StatusKind> {
        let mut all = self.status_immunities.clone();
        for &status in self.rank.status_immunities() {
            if !all.contains(&status) {
                all.push(status);
            }
        }
        all
    }
}

/// What kind of foe a monster is (`PLAN.md`, Categorias de monstro). One
/// that another calls into the battle is a summon on top of its rank
/// ([`crate::Combatant::summoned`]).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum MonsterRank {
    /// Met in any fight of its place.
    #[default]
    Common,
    /// One a place's fights draw now and then, stronger than its commons.
    Elite,
    /// A rare foe of a few spots of a place, back hours after it falls.
    Miniboss,
    /// The story's foes, and the ones met at a fixed spot.
    Boss,
}

impl MonsterRank {
    /// Whether it is a plain foe.
    #[must_use]
    pub fn is_common(&self) -> bool {
        *self == Self::Common
    }

    /// A Miniboss's or a Boss's firmness: when a hostile status ends on it,
    /// the same status cannot take hold again for 30 s, a Mana Drain takes
    /// half, and skills against bosses count.
    #[must_use]
    pub fn is_sturdy(self) -> bool {
        matches!(self, Self::Miniboss | Self::Boss)
    }

    /// The statuses its rank never takes, on top of its own immunities: a
    /// Boss is never Stunned, Silenced or Exhausted, since any of them
    /// would settle the fight at once. Not even a Disease lets them through.
    #[must_use]
    pub fn status_immunities(self) -> &'static [StatusKind] {
        match self {
            Self::Boss => &[StatusKind::Stun, StatusKind::Silence, StatusKind::Exhaust],
            Self::Common | Self::Elite | Self::Miniboss => &[],
        }
    }
}

/// A line said in battle about a foe ([`CombatantSetup::lines`]): when it
/// happens, the battle stops until the player reads it.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FoeLine {
    /// What makes it said.
    pub when: LineTrigger,
    /// Fluent message id of the name of who says it (`hero-rain`): only said
    /// while that combatant stands in the battle.
    pub speaker: String,
    /// Fluent message id of the line.
    pub message: String,
}

/// What makes a [`FoeLine`] said.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineTrigger {
    /// A blow it cannot be hurt by lands on it
    /// ([`CombatantSetup::immune_to`]).
    ShrugsOff,
}

/// A chance to run from a foe ([`CombatantSetup::escape_offer`]).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EscapeOffer {
    /// The foe's HP share, in percent, that opens it.
    pub at_hp_percent: u8,
    /// How long it stays open.
    pub seconds: u16,
    /// Fluent message id of what is said ("It's our chance to escape!").
    pub message: String,
}

/// Why a [`BattleSetup`] was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SetupError {
    /// A side has no combatants or more than the maximum.
    #[error("{side:?} must have 1..={MAX_PER_SIDE} combatants, has {count}")]
    SideSize {
        /// The side.
        side: Side,
        /// How many it has.
        count: usize,
    },
    /// A combatant's stats break a range rule.
    #[error("combatant `{name}`: {reason}")]
    InvalidStats {
        /// Display name id of the combatant.
        name: String,
        /// The broken rule.
        reason: String,
    },
    /// A reference to an action that has no definition.
    #[error("`{owner}` refers to unknown action `{action}`")]
    UnknownAction {
        /// Who refers to it.
        owner: String,
        /// The missing id.
        action: ActionId,
    },
    /// A reference to an item that has no definition.
    #[error("`{owner}` refers to unknown item `{item}`")]
    UnknownItem {
        /// Who refers to it.
        owner: String,
        /// The missing id.
        item: ItemId,
    },
    /// An action used in a slot meant for another category.
    #[error("`{owner}` uses action `{action}` as {expected}, but it is {found:?}")]
    WrongCategory {
        /// Who uses it.
        owner: String,
        /// The action.
        action: ActionId,
        /// What the slot accepts.
        expected: &'static str,
        /// The action's actual category.
        found: ActionCategory,
    },
    /// An action definition is internally inconsistent.
    #[error("action `{action}`: {reason}")]
    InvalidAction {
        /// The action.
        action: ActionId,
        /// The broken rule.
        reason: String,
    },
    /// A combatant has no AI but the engine must control it.
    #[error("combatant `{name}` is engine-controlled but has no `ai`")]
    MissingAi {
        /// Display name id of the combatant.
        name: String,
    },
    /// A guest outside the party or a leader outside the enemies.
    #[error("combatant `{name}`: {reason}")]
    MisplacedRole {
        /// Display name id of the combatant.
        name: String,
        /// The broken rule.
        reason: &'static str,
    },
    /// An action raises a fallen ally into a form the encounter lacks.
    #[error("`{owner}` can raise into form `{form}`, which the encounter lacks")]
    UnknownForm {
        /// Who knows the action.
        owner: String,
        /// The missing form key.
        form: String,
    },
    /// An AI profile is malformed or refers to something the combatant cannot do.
    #[error("combatant `{name}` AI: {reason}")]
    InvalidAi {
        /// Display name id of the combatant.
        name: String,
        /// The broken rule.
        reason: String,
    },
}

impl BattleSetup {
    /// Checks every rule a battle relies on.
    pub(crate) fn validate(&self, party_control: PartyControl) -> Result<(), SetupError> {
        for (id, action) in &self.actions {
            validate_action(id, action)?;
        }
        for (id, item) in &self.items {
            let action = self.action(id.as_str(), &item.action)?;
            expect_category(
                id.as_str(),
                &item.action,
                action,
                &[ActionCategory::Item],
                "an item",
            )?;
        }
        for id in self.encounter.inventory.keys() {
            if !self.items.contains_key(id) {
                return Err(SetupError::UnknownItem {
                    owner: "inventory".to_owned(),
                    item: id.clone(),
                });
            }
        }

        for (side, members) in [
            (Side::Party, &self.encounter.party),
            (Side::Enemies, &self.encounter.enemies),
        ] {
            if members.is_empty() || members.len() > MAX_PER_SIDE {
                return Err(SetupError::SideSize {
                    side,
                    count: members.len(),
                });
            }
            for member in members {
                let misplaced = match side {
                    Side::Party if member.leader => Some("only enemies can be leaders"),
                    Side::Enemies if member.guest => Some("only party members can be guests"),
                    Side::Party if !member.guest && !member.items.is_empty() => {
                        Some("heroes use the party's bag; only guests carry items of their own")
                    }
                    _ => None,
                };
                if let Some(reason) = misplaced {
                    return Err(SetupError::MisplacedRole {
                        name: member.name.clone(),
                        reason,
                    });
                }
                let engine_controlled =
                    side == Side::Enemies || party_control == PartyControl::Ai || member.guest;
                self.validate_combatant(member, engine_controlled)?;
            }
        }
        for form in self.encounter.forms.values() {
            // Forms are what monsters turn into.
            self.validate_combatant(form, true)?;
        }
        Ok(())
    }

    fn validate_combatant(
        &self,
        member: &CombatantSetup,
        engine_controlled: bool,
    ) -> Result<(), SetupError> {
        let name = member.name.as_str();
        if let Some(reason) = member.stats.violation() {
            return Err(SetupError::InvalidStats {
                name: name.to_owned(),
                reason,
            });
        }
        if member
            .hp
            .is_some_and(|hp| hp == 0 || hp > member.stats.max_hp)
        {
            return Err(SetupError::InvalidStats {
                name: name.to_owned(),
                reason: "hp must be in 1..=maxHp".to_owned(),
            });
        }
        if member.mp.is_some_and(|mp| mp > member.stats.max_mp) {
            return Err(SetupError::InvalidStats {
                name: name.to_owned(),
                reason: "mp must be in 0..=maxMp".to_owned(),
            });
        }

        let attack = self.action(name, &member.attack)?;
        expect_category(
            name,
            &member.attack,
            attack,
            &[ActionCategory::Attack],
            "attack",
        )?;
        for id in &member.actions {
            let action = self.action(name, id)?;
            expect_category(
                name,
                id,
                action,
                &[ActionCategory::Magic, ActionCategory::Technic],
                "a spell or technic",
            )?;
            let forms: &[String] = match &action.effect {
                Effect::Reanimate { into } => std::slice::from_ref(into),
                Effect::Summon { forms, .. } => forms,
                _ => &[],
            };
            if let Some(form) = forms
                .iter()
                .find(|form| !self.encounter.forms.contains_key(*form))
            {
                return Err(SetupError::UnknownForm {
                    owner: name.to_owned(),
                    form: form.clone(),
                });
            }
        }
        for id in member.items.keys() {
            if !self.items.contains_key(id) {
                return Err(SetupError::UnknownItem {
                    owner: name.to_owned(),
                    item: id.clone(),
                });
            }
        }

        match &member.ai {
            Some(Ai::Script(profile)) => self.validate_ai(member, profile),
            Some(Ai::Gambits(gambits)) => self.validate_gambits(member, gambits),
            None if engine_controlled => Err(SetupError::MissingAi {
                name: name.to_owned(),
            }),
            None => Ok(()),
        }
    }

    /// The action an AI act runs: a known action, the attack, or an item of
    /// the catalog.
    fn act_action(&self, member: &CombatantSetup, act: &AiAct) -> Result<&ActionDef, SetupError> {
        let action_id = match act {
            AiAct::Attack => &member.attack,
            AiAct::Action { id } => {
                if !member.actions.contains(id) {
                    return Err(SetupError::InvalidAi {
                        name: member.name.clone(),
                        reason: format!("uses `{id}`, which it does not know"),
                    });
                }
                id
            }
            AiAct::Item { id } => match self.items.get(id) {
                Some(item) => &item.action,
                None => {
                    return Err(SetupError::UnknownItem {
                        owner: member.name.clone(),
                        item: id.clone(),
                    });
                }
            },
        };
        self.action(&member.name, action_id)
    }

    /// Each gambit's action exists and fits whom it looks at: foes for
    /// actions on the other side, the hero for actions on itself, knocked-out
    /// allies for revivals.
    fn validate_gambits(
        &self,
        member: &CombatantSetup,
        gambits: &[Gambit],
    ) -> Result<(), SetupError> {
        for gambit in gambits {
            let action = self.act_action(member, &gambit.act)?;
            let fits = match action.target {
                TargetRule::SingleEnemy | TargetRule::AllEnemies | TargetRule::RandomEnemies => {
                    gambit.who == GambitSubject::Foe
                }
                TargetRule::User => gambit.who == GambitSubject::User,
                TargetRule::SingleAlly | TargetRule::AllAllies => gambit.who != GambitSubject::Foe,
                TargetRule::OtherAlly => gambit.who == GambitSubject::Ally,
            } && action.effect.targets_knocked_out() == gambit.when.wants_knocked_out();
            if !fits {
                return Err(SetupError::InvalidAi {
                    name: member.name.clone(),
                    reason: format!("gambit {gambit:?} does not fit its action"),
                });
            }
        }
        Ok(())
    }

    fn validate_ai(&self, member: &CombatantSetup, profile: &AiProfile) -> Result<(), SetupError> {
        let invalid = |reason: String| SetupError::InvalidAi {
            name: member.name.clone(),
            reason,
        };

        if profile.phases.first().map(|phase| phase.from_hp_percent) != Some(100) {
            return Err(invalid(
                "the first phase must start at fromHpPercent 100".to_owned(),
            ));
        }
        if profile
            .phases
            .windows(2)
            .any(|pair| pair[1].from_hp_percent >= pair[0].from_hp_percent)
        {
            return Err(invalid(
                "phases must have decreasing fromHpPercent".to_owned(),
            ));
        }

        for phase in &profile.phases {
            if phase.rules.is_empty() {
                return Err(invalid(format!(
                    "phase {} has no rules",
                    phase.from_hp_percent
                )));
            }
            for rule in &phase.rules {
                for condition in rule.when.parts() {
                    if let Condition::EveryFewActions { min, max } = *condition
                        && (min == 0 || min > max)
                    {
                        return Err(invalid(format!(
                            "everyFewActions needs 1 <= min <= max, got {min}..={max}"
                        )));
                    }
                    if let Condition::Opening { percent } = *condition
                        && !(1..100).contains(&percent)
                    {
                        return Err(invalid(format!(
                            "opening needs a chance of 1 to 99%, got {percent}"
                        )));
                    }
                }
                let action = self.act_action(member, &rule.act)?;
                if !pick_fits(&rule.target, action) {
                    return Err(invalid(format!(
                        "target {:?} does not fit action {:?}",
                        rule.target, rule.act
                    )));
                }
            }
        }
        Ok(())
    }

    fn action(&self, owner: &str, id: &ActionId) -> Result<&ActionDef, SetupError> {
        self.actions
            .get(id)
            .ok_or_else(|| SetupError::UnknownAction {
                owner: owner.to_owned(),
                action: id.clone(),
            })
    }
}

fn validate_action(id: &ActionId, action: &ActionDef) -> Result<(), SetupError> {
    let invalid = |reason: &str| {
        Err(SetupError::InvalidAction {
            action: id.clone(),
            reason: reason.to_owned(),
        })
    };

    match &action.effect {
        Effect::Revive { hp_percent } if !(1..=100).contains(hp_percent) => {
            invalid("hpPercent must be 1..=100")
        }
        Effect::Revive { .. } if !action.target.on_own_side() => {
            invalid("revive must target the user's side")
        }
        Effect::Devour if action.target != TargetRule::SingleAlly => {
            invalid("devour targets a single ally")
        }
        Effect::Reanimate { .. }
            if !matches!(
                action.target,
                TargetRule::SingleAlly | TargetRule::AllAllies
            ) =>
        {
            invalid("reanimate targets the user's side")
        }
        Effect::Summon { .. } if action.target != TargetRule::User => {
            invalid("summon targets the user")
        }
        Effect::Summon { up_to, count, .. }
            if !(1..=MAX_PER_SIDE).contains(&usize::from(*up_to))
                || !(1..=MAX_PER_SIDE).contains(&usize::from(*count)) =>
        {
            invalid("upTo and count must be 1..=8")
        }
        Effect::Summon { forms, single, .. } if single.iter().any(|f| !forms.contains(f)) => {
            invalid("a single form must be one of the forms")
        }
        Effect::TrueDamage { percent } if !(1..=100).contains(percent) => {
            invalid("percent must be 1..=100")
        }
        Effect::Flee if action.target != TargetRule::User => invalid("flee targets the user"),
        Effect::Steal { .. } if action.target != TargetRule::SingleEnemy => {
            invalid("steal targets a single enemy")
        }
        Effect::ApplyStatus { accuracy, .. } if !(1..=100).contains(accuracy) => {
            invalid("accuracy must be 1..=100")
        }
        Effect::ApplyStatus {
            status,
            duration_ticks,
            ..
        } => match (status.needs_duration(), duration_ticks) {
            (true, None | Some(0)) => invalid("this status needs a durationTicks above 0"),
            (false, Some(_)) => invalid("this status takes no durationTicks"),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

fn expect_category(
    owner: &str,
    id: &ActionId,
    action: &ActionDef,
    allowed: &[ActionCategory],
    expected: &'static str,
) -> Result<(), SetupError> {
    if allowed.contains(&action.category) {
        Ok(())
    } else {
        Err(SetupError::WrongCategory {
            owner: owner.to_owned(),
            action: id.clone(),
            expected,
            found: action.category,
        })
    }
}

/// Whether an AI target pick can aim the given action.
fn pick_fits(pick: &TargetPick, action: &ActionDef) -> bool {
    let revive = action.effect.targets_knocked_out();
    match action.target {
        TargetRule::SingleEnemy => matches!(
            pick,
            TargetPick::RandomOpponent
                | TargetPick::LowestHpOpponent
                | TargetPick::OpponentWithStatus { .. }
        ),
        TargetRule::SingleAlly if revive => matches!(
            pick,
            TargetPick::KnockedOutAlly | TargetPick::KnockedOutAllyNamed { .. }
        ),
        TargetRule::OtherAlly => matches!(
            pick,
            TargetPick::RandomAlly | TargetPick::LowestHpAlly | TargetPick::AllyNamed { .. }
        ),
        TargetRule::SingleAlly => matches!(
            pick,
            TargetPick::User
                | TargetPick::RandomAlly
                | TargetPick::LowestHpAlly
                | TargetPick::AllyNamed { .. }
        ),
        TargetRule::AllEnemies
        | TargetRule::AllAllies
        | TargetRule::RandomEnemies
        | TargetRule::User => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{catalog_setup, fighter};

    #[test]
    fn accepts_the_test_setup() {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);

        assert_eq!(setup.validate(PartyControl::Player), Ok(()));
    }

    #[test]
    fn guests_belong_to_the_party_and_leaders_to_the_enemies() {
        let mut guest = fighter("wolf");
        guest.guest = true;
        let setup = catalog_setup(vec![fighter("hero")], vec![guest]);

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::MisplacedRole { .. })
        ));

        let mut leader = fighter("hero");
        leader.leader = true;
        let setup = catalog_setup(vec![leader], vec![fighter("wolf")]);

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::MisplacedRole { .. })
        ));
    }

    #[test]
    fn a_creature_can_only_be_raised_into_a_form_of_the_encounter() {
        let mut lich = fighter("lich");
        lich.actions.push(ActionId::new("raise"));
        let mut setup = catalog_setup(vec![fighter("hero")], vec![lich]);
        setup.encounter.forms.clear();

        assert_eq!(
            setup.validate(PartyControl::Player),
            Err(SetupError::UnknownForm {
                owner: "lich".to_owned(),
                form: "skeleton".to_owned(),
            })
        );
    }

    #[test]
    fn heroes_may_pass_9999_max_hp_and_999_max_mp() {
        let mut hero = fighter("hero");
        hero.stats.max_hp = 14_000;
        hero.stats.max_mp = 1200;

        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);
        assert_eq!(setup.validate(PartyControl::Player), Ok(()));
    }

    #[test]
    fn rejects_an_empty_side() {
        let setup = catalog_setup(vec![fighter("hero")], Vec::new());

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::SideSize {
                side: Side::Enemies,
                count: 0
            })
        ));
    }

    #[test]
    fn rejects_an_unknown_spell() {
        let mut hero = fighter("hero");
        hero.actions.push(ActionId::new("meteor"));
        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::UnknownAction { .. })
        ));
    }

    #[test]
    fn rejects_a_spell_in_the_attack_slot() {
        let mut hero = fighter("hero");
        hero.attack = ActionId::new("fire");
        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::WrongCategory { .. })
        ));
    }

    #[test]
    fn requires_ai_for_an_ai_controlled_party() {
        let mut hero = fighter("hero");
        hero.ai = None;
        let setup = catalog_setup(vec![hero], vec![fighter("wolf")]);

        assert!(matches!(
            setup.validate(PartyControl::Ai),
            Err(SetupError::MissingAi { .. })
        ));
    }

    #[test]
    fn rejects_a_timed_status_without_duration() {
        let mut setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        let haste = setup.actions.get_mut(&ActionId::new("haste")).unwrap();
        haste.effect = Effect::ApplyStatus {
            status: StatusKind::Haste,
            duration_ticks: None,
            accuracy: 100,
            potency: 0,
        };

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::InvalidAction { .. })
        ));
    }
}
