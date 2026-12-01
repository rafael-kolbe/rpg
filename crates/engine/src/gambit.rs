//! Gambits: how a hero fights on its own (auto-battle, guests).
//!
//! A hero carries an ordered list of [`Gambit`]s, each "who, when, what":
//! *Ally: HP below 35% → Potion*, *Foe: any → Aimed Shot*. When the hero
//! decides, the first gambit that finds a target it can help (or hurt) wins;
//! when none does, it attacks. The list is the hero's own, so the player can
//! one day set it like the gambits of Final Fantasy XII.
//!
//! The list says what to try; the engine judges each try. A gambit is
//! skipped when its action would do nothing: damage the foe is immune to, a
//! status it is immune to or already has, healing on full HP, a cure with
//! nothing to cure, the target another ally is already helping that way.
//! Like the player, a hero knows a foe's weaknesses, resistances and
//! immunities, and its attributes, only once the foe is analyzed
//! ([`StatusKind::Analyzed`]); before that it judges as if the foe had no
//! defense, evasion or affinity (its HP and statuses show).
//! Among the targets left it takes the one where the action is worth the
//! most ([`Battle::worth`]): the foe weak to the element, the blow that
//! knocks out, the ally lowest on HP.

use std::mem::discriminant;

use serde::{Deserialize, Serialize};

use crate::action::{ActionCategory, ActionDef, Effect, TargetRule};
use crate::ai::AiAct;
use crate::battle::{Battle, CommandKind};
use crate::combatant::Combatant;
use crate::damage::{MAX_DAMAGE, heal, status_chance};
use crate::element::{self, Element};
use crate::ids::CombatantId;
use crate::preview::{Knowledge, Preview, known, preview_on};
use crate::status::{POISON_INTERVAL_TICKS, StatusKind};

/// One line of a hero's auto-battle: who it aims at, when, and what it does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gambit {
    /// Whom the gambit looks at.
    pub who: GambitSubject,
    /// What that combatant must meet.
    #[serde(default)]
    pub when: GambitCondition,
    /// What the hero does to it.
    pub act: AiAct,
}

/// Whom a [`Gambit`] looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GambitSubject {
    /// An opponent.
    Foe,
    /// Someone on the hero's side, the hero included.
    Ally,
    /// The hero itself.
    User,
}

/// What the combatant a [`Gambit`] looks at must meet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum GambitCondition {
    /// Anyone standing.
    #[default]
    Any,
    /// HP below a share of max HP.
    HpBelow {
        /// Threshold, in percent.
        percent: u8,
    },
    /// HP at or above a share of max HP.
    HpAtLeast {
        /// Threshold, in percent.
        percent: u8,
    },
    /// MP below a share of max MP (never true without MP).
    MpBelow {
        /// Threshold, in percent.
        percent: u8,
    },
    /// Has the status.
    HasStatus {
        /// The status.
        status: StatusKind,
    },
    /// Does not have the status.
    LacksStatus {
        /// The status.
        status: StatusKind,
    },
    /// Knocked out (for revival).
    KnockedOut,
    /// Known to take more than plain damage from the element.
    WeakTo {
        /// The element.
        element: Element,
    },
    /// The leader of the other side (the boss).
    Leader,
    /// The standing member of its side with the most max HP (the lowest id
    /// on a tie): the boss, or the toughest of a pack.
    Toughest,
    /// Standing, but not the toughest of its side: the boss's escort. Holds
    /// for no one once the toughest stands alone.
    NotToughest,
    /// Anyone standing, while at least `count` foes stand (for actions that
    /// hit a whole side).
    FoesAtLeast {
        /// Foes standing.
        count: u8,
    },
}

impl GambitCondition {
    /// Whether the condition looks at knocked-out combatants.
    pub(crate) fn wants_knocked_out(self) -> bool {
        self == Self::KnockedOut
    }
}

/// A knockout is worth, on top of the blow, a quarter of the foe's max HP.
const KNOCKOUT_SHARE: u64 = 4;
/// A buff or a cure counts as a tenth of the target's max HP.
const SUPPORT_SHARE: u64 = 10;

impl Battle {
    /// The command of the first gambit that applies, if any.
    pub(crate) fn follow_gambits(
        &self,
        actor: CombatantId,
        gambits: &[Gambit],
    ) -> Option<(CommandKind, Option<CombatantId>)> {
        gambits
            .iter()
            .find_map(|gambit| self.try_gambit(actor, gambit))
    }

    /// The basic attack on the foe it hurts the most, when one is worth it.
    pub(crate) fn best_attack(&self, actor: CombatantId) -> Option<CombatantId> {
        let def = self.def_of(actor, &self.combatants[usize::from(actor.0)].attack)?;
        self.best_target(actor, def, self.combatants.iter().filter(|c| !c.is_out()))
    }

    fn try_gambit(
        &self,
        actor: CombatantId,
        gambit: &Gambit,
    ) -> Option<(CommandKind, Option<CombatantId>)> {
        let kind = gambit.act.command();
        let (action, _) = self.resolve_command(actor, &kind).ok()?;
        let def = self.def_of(actor, &action)?;
        self.check_usable(actor, def).ok()?;
        // One healer at a time: while an ally restores HP, the others fight.
        if restores_hp(&def.effect) && self.healing_underway(actor) {
            return None;
        }
        let subjects: Vec<&Combatant> = self.subjects(actor, gambit).collect();
        if subjects.is_empty() {
            return None;
        }
        if def.target.needs_target() {
            let target = self.best_target(actor, def, subjects.into_iter())?;
            return Some((kind, Some(target)));
        }
        // A whole side, or the user: worth it if it helps (or hurts) anyone.
        let reached = self.combatants.iter().filter(|c| {
            self.is_eligible(actor, def, c.id) && (def.target != TargetRule::User || c.id == actor)
        });
        let total: u64 = reached.map(|c| self.worth(actor, def, c)).sum();
        (total > 0).then_some((kind, None))
    }

    /// Who meets the gambit's subject and condition.
    fn subjects<'a>(
        &'a self,
        actor: CombatantId,
        gambit: &'a Gambit,
    ) -> impl Iterator<Item = &'a Combatant> + 'a {
        let me = &self.combatants[usize::from(actor.0)];
        let foes_standing = self
            .combatants
            .iter()
            .filter(|c| c.side != me.side && !c.is_out())
            .count();
        self.combatants.iter().filter(move |c| {
            let whose = match gambit.who {
                GambitSubject::Foe => c.side != me.side,
                GambitSubject::Ally => c.side == me.side,
                GambitSubject::User => c.id == actor,
            };
            whose
                && !c.has_fled()
                && c.is_knocked_out() == gambit.when.wants_knocked_out()
                && meets(
                    c,
                    known(me, c),
                    gambit.when,
                    foes_standing,
                    self.toughest(c.side),
                )
        })
    }

    /// The standing member of `side` with the most max HP, the lowest id on
    /// a tie.
    fn toughest(&self, side: crate::ids::Side) -> Option<CombatantId> {
        self.combatants
            .iter()
            .filter(|c| c.side == side && !c.is_out())
            .max_by(|a, b| a.stats.max_hp.cmp(&b.stats.max_hp).then(b.id.cmp(&a.id)))
            .map(|c| c.id)
    }

    /// The candidate where `def` is worth the most (the lowest id on a tie),
    /// leaving out the useless ones and those an ally already helps that way.
    fn best_target<'a>(
        &self,
        actor: CombatantId,
        def: &ActionDef,
        candidates: impl Iterator<Item = &'a Combatant>,
    ) -> Option<CombatantId> {
        candidates
            .filter(|c| self.is_eligible(actor, def, c.id) && !self.helped(actor, def, c.id))
            .map(|c| (self.worth(actor, def, c), c.id))
            .filter(|&(worth, _)| worth > 0)
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|(_, id)| id)
    }

    /// Whether another member of the actor's side already aims the same kind
    /// of help at `target` (two revivals of one ally).
    fn helped(&self, actor: CombatantId, def: &ActionDef, target: CombatantId) -> bool {
        if !def.target.on_own_side() {
            return false;
        }
        let same = |action: &crate::ids::ActionId| {
            self.actions
                .get(action)
                .is_some_and(|a| discriminant(&a.effect) == discriminant(&def.effect))
        };
        self.allies_plans(actor)
            .any(|(planned_target, action)| planned_target == Some(target) && same(&action))
    }

    /// Whether an ally already restores HP: an action in the queue, or the
    /// plan of an ally who acts first.
    fn healing_underway(&self, actor: CombatantId) -> bool {
        self.allies_plans(actor).any(|(_, action)| {
            self.actions
                .get(&action)
                .is_some_and(|a| restores_hp(&a.effect))
        })
    }

    /// What the actor's allies are about to do: their queued actions, and
    /// the plans of those who act before it (a fuller gauge; the lower id on
    /// a tie), so two heroes never both give way to each other.
    fn allies_plans(
        &self,
        actor: CombatantId,
    ) -> impl Iterator<Item = (Option<CombatantId>, crate::ids::ActionId)> + '_ {
        let me = &self.combatants[usize::from(actor.0)];
        let queued = self
            .queue
            .iter()
            .filter(move |queued| {
                queued.actor != actor
                    && self.combatants[usize::from(queued.actor.0)].side == me.side
            })
            .map(|queued| (queued.target, queued.action.clone()));
        let planned = self
            .combatants
            .iter()
            .filter(move |c| {
                c.side == me.side
                    && c.id != actor
                    && (c.atb > me.atb || (c.atb == me.atb && c.id < actor))
            })
            .filter_map(move |c| {
                let intent = c.intent.as_ref()?;
                Some((intent.target, self.action_of(c.id, &intent.kind).0))
            });
        queued.chain(planned)
    }

    /// What `def` from `actor` is worth on `target`, in HP or its
    /// equivalent; 0 when it would do nothing.
    pub(crate) fn worth(&self, actor: CombatantId, def: &ActionDef, target: &Combatant) -> u64 {
        let user = &self.combatants[usize::from(actor.0)];
        let hostile = target.side != user.side;
        // A blow it is known to shrug off (a plain attack on a Water
        // Elemental) is worth nothing.
        if def.effect.deals_damage() && known(user, target).shrugs_off(def.category) {
            return 0;
        }
        match &def.effect {
            Effect::PhysicalDamage { .. } | Effect::MagicalDamage { .. } => {
                match preview_on(user, def, target) {
                    Some(Preview::Damage {
                        min,
                        max,
                        hit_percent,
                    }) => {
                        let mean = u64::midpoint(u64::from(min), u64::from(max));
                        damage_worth(target, mean * u64::from(hit_percent.unwrap_or(100)) / 100)
                    }
                    _ => 0,
                }
            }
            Effect::Heal { power } => restore_worth(
                target,
                heal(*power, user.stats.level, user.stats.attributes.magic),
            ),
            Effect::RestoreHp { amount, .. } => restore_worth(target, u64::from(*amount)),
            Effect::RestoreMp { amount, .. } => {
                let casts = target
                    .actions
                    .iter()
                    .any(|id| self.actions.get(id).is_some_and(|a| a.mp_cost > 0));
                let missing = target.stats.max_mp - target.mp;
                if casts {
                    u64::from((*amount).min(missing))
                } else {
                    0
                }
            }
            // A spent spirit does not come back.
            Effect::Revive { .. } if target.has_status(StatusKind::Death) => 0,
            Effect::Revive { hp_percent } => {
                let max = u64::from(target.stats.max_hp);
                max + max * u64::from(*hp_percent) / 100
            }
            Effect::ApplyStatus {
                status,
                duration_ticks,
                accuracy,
                ..
            } => status_worth(
                (user, target),
                known(user, target),
                hostile,
                *status,
                *duration_ticks,
                *accuracy,
                self,
            ),
            Effect::RemoveStatus { statuses } => {
                let cured = statuses
                    .iter()
                    .filter(|&&s| s.is_harmful() && target.has_status(s))
                    .count();
                u64::try_from(cured).unwrap_or(0) * support(target)
            }
            Effect::Devour => {
                if hostile {
                    0
                } else {
                    u64::from(target.hp)
                }
            }
            Effect::Identify => {
                if hostile && !target.has_status(StatusKind::Analyzed) {
                    support(target)
                } else {
                    0
                }
            }
            Effect::Steal { .. } => u64::from(hostile),
            Effect::DrainMp { .. }
            | Effect::GiveMp { .. }
            | Effect::Dispel { .. }
            | Effect::ApplyRandomStatuses { .. } => utility_worth(&def.effect, target, hostile),
            Effect::Flee => 0,
            Effect::Reanimate { .. } | Effect::Summon { .. } => 1,
        }
    }
}

/// What MP moved, a buff taken off, or statuses drawn are worth on
/// `target`.
fn utility_worth(effect: &Effect, target: &Combatant, hostile: bool) -> u64 {
    match effect {
        Effect::DrainMp { amount } if hostile => u64::from((*amount).min(target.mp)),
        Effect::GiveMp { amount } if !hostile => {
            u64::from((*amount).min(target.stats.max_mp - target.mp))
        }
        Effect::Dispel { .. } if hostile => {
            let buffs = target
                .statuses
                .iter()
                .filter(|s| !s.kind.is_harmful())
                .count();
            u64::try_from(buffs).unwrap_or(0) * support(target)
        }
        Effect::ApplyRandomStatuses { count, .. } if hostile => {
            u64::from(*count) * u64::from(target.hp) / 4
        }
        _ => 0,
    }
}

/// Whether the effect gives back HP (a cure spell, a potion).
fn restores_hp(effect: &Effect) -> bool {
    matches!(effect, Effect::Heal { .. } | Effect::RestoreHp { .. })
}

/// Whether `combatant` meets `condition`, with `foes_standing` foes of the
/// gambit's owner still standing and the toughest of its own side known.
fn meets(
    combatant: &Combatant,
    known: Knowledge,
    condition: GambitCondition,
    foes_standing: usize,
    toughest_of_its_side: Option<CombatantId>,
) -> bool {
    match condition {
        GambitCondition::Any | GambitCondition::KnockedOut => true,
        GambitCondition::HpBelow { percent } => combatant.hp_percent() < u16::from(percent),
        GambitCondition::HpAtLeast { percent } => combatant.hp_percent() >= u16::from(percent),
        GambitCondition::MpBelow { percent } => {
            combatant.stats.max_mp > 0
                && u32::from(combatant.mp) * 100
                    < u32::from(percent) * u32::from(combatant.stats.max_mp)
        }
        GambitCondition::HasStatus { status } => combatant.has_status(status),
        GambitCondition::LacksStatus { status } => !combatant.has_status(status),
        GambitCondition::WeakTo { element } => known.attunement().is_some_and(|defense| {
            matches!(element::outcome(Some(element), defense), element::Outcome::Damage(ratio) if ratio.raises())
        }),
        GambitCondition::Leader => combatant.leader,
        GambitCondition::Toughest => toughest_of_its_side == Some(combatant.id),
        GambitCondition::NotToughest => {
            !combatant.is_out() && toughest_of_its_side.is_some_and(|id| id != combatant.id)
        }
        GambitCondition::FoesAtLeast { count } => foes_standing >= usize::from(count),
    }
}

/// Expected damage, worth what it takes (no more than the HP left). A
/// knockout keeps the blow's full worth plus a quarter of the foe's max HP
/// (it stops acting), so finishing a foe beats spreading blows. Hitting a
/// sleeper wakes it: half the worth.
fn damage_worth(target: &Combatant, damage: u64) -> u64 {
    let damage = damage.min(MAX_DAMAGE);
    if damage == 0 {
        return 0;
    }
    let hp = u64::from(target.hp);
    let mut worth = damage.min(hp);
    if damage >= hp {
        worth = damage + u64::from(target.stats.max_hp) / KNOCKOUT_SHARE;
    }
    if target.has_status(StatusKind::Sleep) {
        worth /= 2;
    }
    worth.max(1)
}

/// HP actually restored, counting more the lower the target is.
fn restore_worth(target: &Combatant, amount: u64) -> u64 {
    let missing = u64::from(target.stats.max_hp - target.hp);
    let restored = amount.min(missing);
    restored * (200 - u64::from(target.hp_percent().min(100))) / 100
}

/// A tenth of the target's max HP, at least 1.
fn support(target: &Combatant) -> u64 {
    (u64::from(target.stats.max_hp) / SUPPORT_SHARE).max(1)
}

/// What a status is worth on `target`: harmful ones on foes (by the chance
/// to land), helpful ones on allies; nothing when immune or already there.
fn status_worth(
    (user, target): (&Combatant, &Combatant),
    known: Knowledge,
    hostile: bool,
    status: StatusKind,
    duration_ticks: Option<u16>,
    accuracy: u8,
    battle: &Battle,
) -> u64 {
    if known.immune_to(status) || target.has_status(status) || hostile != status.is_harmful() {
        return 0;
    }
    if !hostile {
        return support(target);
    }
    let hp = u64::from(target.hp);
    let value = match status {
        StatusKind::Poison => {
            let pulses = u64::from(duration_ticks.unwrap_or(0) / POISON_INTERVAL_TICKS);
            let per_pulse = u64::from(crate::conditions::poison_pulse(&user.stats));
            (pulses * per_pulse).min(hp)
        }
        StatusKind::Silence => {
            let casts = target.actions.iter().any(|id| {
                battle
                    .actions
                    .get(id)
                    .is_some_and(|a| a.category == ActionCategory::Magic)
            });
            if casts { hp / 4 } else { 0 }
        }
        StatusKind::Exhaust => {
            let uses_technics = target.actions.iter().any(|id| {
                battle
                    .actions
                    .get(id)
                    .is_some_and(|a| a.category == ActionCategory::Technic)
            });
            if uses_technics { hp / 4 } else { 0 }
        }
        // Out of the fight for a while, or slowed down.
        _ => hp / 4,
    };
    let chance = status_chance(accuracy, target.stats.attributes.luck);
    value * u64::from(chance) / 100
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{Ai, Intent};
    use crate::battle::PartyControl;
    use crate::ids::{ActionId, ItemId};
    use crate::setup::{CombatantSetup, SetupError};
    use crate::test_support::{catalog_setup, fighter};

    fn gambit(who: GambitSubject, when: GambitCondition, act: AiAct) -> Gambit {
        Gambit { who, when, act }
    }

    fn cast(id: &str) -> AiAct {
        AiAct::Action {
            id: ActionId::new(id),
        }
    }

    fn hero(gambits: Vec<Gambit>) -> CombatantSetup {
        let mut hero = fighter("hero");
        hero.ai = Some(Ai::Gambits(gambits));
        hero
    }

    fn fire_then_attack() -> Vec<Gambit> {
        vec![
            gambit(GambitSubject::Foe, GambitCondition::Any, cast("fire")),
            gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
        ]
    }

    fn battle(party: Vec<CombatantSetup>, enemies: Vec<CombatantSetup>) -> Battle {
        Battle::new(catalog_setup(party, enemies), 7, PartyControl::Player).unwrap()
    }

    fn analyze(battle: &mut Battle, id: CombatantId) {
        battle.apply_status(id, StatusKind::Analyzed, None, &mut Vec::new());
    }

    #[test]
    fn one_hero_takes_the_boss_while_another_clears_its_escort() {
        let on_boss = vec![gambit(
            GambitSubject::Foe,
            GambitCondition::Toughest,
            AiAct::Attack,
        )];
        let on_escort = vec![
            gambit(
                GambitSubject::Foe,
                GambitCondition::NotToughest,
                cast("fire"),
            ),
            gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
        ];
        let mut boss = fighter("boss");
        boss.stats.max_hp = 1200;
        let mut battle = battle(
            vec![hero(on_boss), hero(on_escort)],
            vec![fighter("goblin"), boss],
        );
        let (goblin, boss) = (CombatantId(2), CombatantId(3));

        assert_eq!(
            battle.decide(CombatantId(0)),
            (CommandKind::Attack, Some(boss))
        );
        assert_eq!(
            battle.decide(CombatantId(1)),
            (cast("fire").command(), Some(goblin))
        );

        battle.knock_out(goblin, &mut Vec::new());

        assert_eq!(
            battle.decide(CombatantId(1)),
            (CommandKind::Attack, Some(boss))
        );
    }

    #[test]
    fn a_foe_known_to_shrug_off_plain_attacks_gets_spells_instead() {
        let mut spirit = fighter("spirit");
        spirit.immune_to = vec![crate::action::ActionCategory::Attack];
        let attack_then_fire = vec![
            gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
            gambit(GambitSubject::Foe, GambitCondition::Any, cast("fire")),
        ];
        let mut battle = battle(vec![hero(attack_then_fire)], vec![spirit]);
        assert_eq!(
            battle.decide(CombatantId(0)).0,
            CommandKind::Attack,
            "not known yet"
        );

        analyze(&mut battle, CombatantId(1));

        assert_eq!(battle.decide(CombatantId(0)).0, cast("fire").command());
    }

    #[test]
    fn an_immunity_is_unknown_until_the_foe_is_analyzed() {
        let mut wolf = fighter("wolf");
        // Water beats Fire: immune.
        wolf.element = crate::test_support::attuned(Element::Water);
        let mut battle = battle(vec![hero(fire_then_attack())], vec![wolf]);
        assert_eq!(battle.decide(CombatantId(0)).0, cast("fire").command());

        analyze(&mut battle, CombatantId(1));

        assert_eq!(
            battle.decide(CombatantId(0)),
            (CommandKind::Attack, Some(CombatantId(1)))
        );
    }

    #[test]
    fn a_spell_goes_to_the_analyzed_foe_weak_to_its_element() {
        let mut weak = fighter("weak");
        // Fire beats Wind.
        weak.element = crate::test_support::attuned(Element::Wind);
        let mut battle = battle(vec![hero(fire_then_attack())], vec![fighter("wolf"), weak]);
        analyze(&mut battle, CombatantId(1));
        analyze(&mut battle, CombatantId(2));

        assert_eq!(
            battle.decide(CombatantId(0)),
            (cast("fire").command(), Some(CombatantId(2)))
        );
    }

    #[test]
    fn healing_waits_for_an_ally_in_need_then_goes_to_the_lowest() {
        let gambits = vec![
            gambit(
                GambitSubject::Ally,
                GambitCondition::HpBelow { percent: 50 },
                cast("cure"),
            ),
            gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
        ];
        let party = vec![hero(gambits), fighter("a"), fighter("b")];
        let mut battle = battle(party, vec![fighter("wolf")]);
        assert_eq!(battle.decide(CombatantId(0)).0, CommandKind::Attack);

        battle.combatant_mut(CombatantId(1)).hp = 120;
        battle.combatant_mut(CombatantId(2)).hp = 60;

        assert_eq!(
            battle.decide(CombatantId(0)),
            (cast("cure").command(), Some(CombatantId(2)))
        );
    }

    #[test]
    fn two_heroes_do_not_heal_the_same_ally() {
        let gambits = vec![
            gambit(
                GambitSubject::Ally,
                GambitCondition::HpBelow { percent: 50 },
                cast("cure"),
            ),
            gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
        ];
        let party = vec![hero(gambits), fighter("healer"), fighter("hurt")];
        let mut battle = battle(party, vec![fighter("wolf")]);
        battle.combatant_mut(CombatantId(2)).hp = 60;
        // The healer acts first: its gauge is fuller.
        battle.combatant_mut(CombatantId(0)).atb = 0;
        battle.combatant_mut(CombatantId(1)).atb = 500;
        battle.combatant_mut(CombatantId(1)).intent = Some(Intent {
            kind: cast("cure").command(),
            target: Some(CombatantId(2)),
        });

        assert_eq!(battle.decide(CombatantId(0)).0, CommandKind::Attack);
    }

    #[test]
    fn while_one_hero_heals_the_others_fight_even_for_another_ally() {
        let heal_then_attack = || {
            vec![
                gambit(
                    GambitSubject::Ally,
                    GambitCondition::HpBelow { percent: 70 },
                    cast("cure"),
                ),
                gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
            ]
        };
        let party = vec![
            hero(heal_then_attack()),
            hero(heal_then_attack()),
            fighter("hurt"),
        ];
        let mut battle = battle(party, vec![fighter("wolf")]);
        for id in 0..3 {
            battle.combatant_mut(CombatantId(id)).hp = 150;
            battle.combatant_mut(CombatantId(id)).atb = 0;
        }
        battle.combatant_mut(CombatantId(0)).atb = 500;
        let first = battle.decide(CombatantId(0));
        assert_eq!(first.0, cast("cure").command(), "the one ahead heals");
        battle.combatant_mut(CombatantId(0)).intent = Some(Intent {
            kind: first.0,
            target: first.1,
        });

        assert_eq!(
            battle.decide(CombatantId(1)).0,
            CommandKind::Attack,
            "the other fights, though a third ally is hurt too"
        );
    }

    #[test]
    fn two_heroes_never_both_give_way_to_each_other() {
        let gambits = || {
            vec![
                gambit(
                    GambitSubject::Ally,
                    GambitCondition::HpBelow { percent: 70 },
                    cast("cure"),
                ),
                gambit(GambitSubject::Foe, GambitCondition::Any, AiAct::Attack),
            ]
        };
        let mut battle = battle(
            vec![hero(gambits()), hero(gambits())],
            vec![fighter("wolf")],
        );
        battle.combatant_mut(CombatantId(1)).hp = 100;
        for id in [0, 1] {
            battle.combatant_mut(CombatantId(id)).atb = 0;
            battle.combatant_mut(CombatantId(id)).intent = Some(Intent {
                kind: cast("cure").command(),
                target: Some(CombatantId(1)),
            });
        }

        // Same gauge: the lower id keeps the heal.
        assert_eq!(battle.decide(CombatantId(0)).0, cast("cure").command());
        assert_eq!(battle.decide(CombatantId(1)).0, CommandKind::Attack);
    }

    #[test]
    fn a_knocked_out_ally_is_brought_back_with_an_item() {
        let feather = ItemId::new("revive-feather");
        let gambits = vec![gambit(
            GambitSubject::Ally,
            GambitCondition::KnockedOut,
            AiAct::Item {
                id: feather.clone(),
            },
        )];
        let mut setup = catalog_setup(vec![hero(gambits), fighter("ally")], vec![fighter("wolf")]);
        setup.encounter.inventory.insert(feather.clone(), 1);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        battle.knock_out(CombatantId(1), &mut Vec::new());

        assert_eq!(
            battle.decide(CombatantId(0)),
            (CommandKind::Item { id: feather }, Some(CombatantId(1)))
        );
    }

    #[test]
    fn a_buff_is_not_cast_again_on_whoever_has_it() {
        let gambits = vec![gambit(
            GambitSubject::Ally,
            GambitCondition::Any,
            cast("haste"),
        )];
        let mut caster = hero(gambits);
        caster.actions.push(ActionId::new("haste"));
        let mut battle = battle(vec![caster], vec![fighter("wolf")]);
        assert_eq!(
            battle.decide(CombatantId(0)),
            (cast("haste").command(), Some(CombatantId(0)))
        );

        battle.apply_status(
            CombatantId(0),
            StatusKind::Haste,
            Some(300),
            &mut Vec::new(),
        );

        assert_eq!(battle.decide(CombatantId(0)).0, CommandKind::Attack);
    }

    #[test]
    fn a_gambit_must_aim_where_its_action_goes() {
        let gambits = vec![gambit(
            GambitSubject::Foe,
            GambitCondition::Any,
            cast("cure"),
        )];
        let setup = catalog_setup(vec![hero(gambits)], vec![fighter("wolf")]);

        assert!(matches!(
            setup.validate(PartyControl::Player),
            Err(SetupError::InvalidAi { .. })
        ));
    }
}
