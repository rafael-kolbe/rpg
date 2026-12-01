//! Applying an action's [`Effect`] to one target.
//!
//! Random rolls happen here; the arithmetic is in [`crate::damage`]. The order
//! of damage modifiers follows `PLAN.md` §3: element and critical are part of
//! the damage, Guard and the barriers halve it, Distracted multiplies the
//! result last, then the 9999 cap applies.

use crate::action::{ActionDef, Affinity, Boosted, Effect};
use crate::battle::Battle;
use crate::conditions::Placement;
use crate::damage::{
    self, CRITICAL_BP, DEATH_UNIT, DISTRACTED_BP, ECHO_BP, FULL_BP, GRAVITY_UNIT, HALF_BP,
    MAX_DAMAGE, after_defense, critical_chance, drain_weight, heal, hit_chance, life_drain,
    plasma_status_chance, with_variance,
};
use crate::element::{self, Element, Ratio};
use crate::event::{BattleEvent, StatusEndReason};
use crate::ids::CombatantId;
use crate::setup::MAX_PER_SIDE;
use crate::stats::{Attributes, from_item};
use crate::status::{Passive, StatusKind};
use utils::numbers::saturating_u32;

/// How an action carries its effect to a target: up close or from afar,
/// and how much stronger or weaker than written (a secondary attribute, an
/// echo). Each share is in basis points of what the effect says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent yes/no traits of one blow, not states of a machine"
)]
pub(crate) struct Delivery {
    /// A close-range blow: Strength drives its damage, Dexterity otherwise.
    pub(crate) melee: bool,
    /// Damage or healing.
    pub(crate) amount_bp: u64,
    /// The chance of a status.
    pub(crate) chance_bp: u64,
    /// How long a status lasts.
    pub(crate) duration_bp: u64,
    /// Never misses ([`crate::Shape::sure_hit`]).
    pub(crate) sure_hit: bool,
    /// Neither Guard nor Barrier softens it ([`crate::Shape::pierce`]).
    pub(crate) pierce: bool,
    /// Share of Defense it ignores, percent.
    pub(crate) ignore_defense: u8,
    /// Critical (or echo) chance added, percent.
    pub(crate) critical_bonus: u8,
    /// Strikes with the element of the weapon in hand.
    pub(crate) weapon_element: bool,
    /// The target's size does not matter.
    pub(crate) ignore_size: bool,
    /// Extra damage on a weakness, percent.
    pub(crate) weakness_bonus: u8,
    /// A blow that comes of another (a reflection, a counterattack, an
    /// electrified strike, a Shadow Bind share): it sets off nothing more.
    pub(crate) secondary: bool,
}

impl Default for Delivery {
    fn default() -> Self {
        Self {
            melee: true,
            amount_bp: FULL_BP,
            chance_bp: FULL_BP,
            duration_bp: FULL_BP,
            sure_hit: false,
            pierce: false,
            ignore_defense: 0,
            critical_bonus: 0,
            weapon_element: false,
            ignore_size: false,
            weakness_bonus: 0,
            secondary: false,
        }
    }
}

/// What a secondary attribute adds: 1% every 5 points.
const SECONDARY_BP_PER_5_POINTS: u64 = 100;

impl Delivery {
    /// How `def` lands when `user` (of these attributes) uses it.
    pub(crate) fn of(def: &ActionDef, user: &Attributes) -> Self {
        let mut delivery = Self {
            melee: def.melee,
            sure_hit: def.shape.sure_hit,
            pierce: def.shape.pierce,
            ignore_defense: def.shape.ignore_defense,
            critical_bonus: def.shape.critical_bonus,
            weapon_element: def.shape.weapon_element,
            ignore_size: def.shape.ignore_size,
            weakness_bonus: def.shape.weakness_bonus,
            ..Self::default()
        };
        if let Some(secondary) = def.secondary {
            let bonus =
                FULL_BP + SECONDARY_BP_PER_5_POINTS * u64::from(user.of(secondary.attribute) / 5);
            match secondary.boosts {
                Boosted::Damage | Boosted::Healing => delivery.amount_bp = bonus,
                Boosted::Chance => delivery.chance_bp = bonus,
                Boosted::Duration => delivery.duration_bp = bonus,
            }
        }
        delivery
    }

    /// A blow that comes of another and sets off nothing more.
    pub(crate) fn secondary() -> Self {
        Self {
            secondary: true,
            ..Self::default()
        }
    }

    /// The same, at `bp` of its damage or healing (an echo).
    pub(crate) fn weakened(self, bp: u64) -> Self {
        Self {
            amount_bp: damage::scale(self.amount_bp, bp),
            ..self
        }
    }
}

/// A status's duration and accuracy as `delivery` carries them.
fn delivered(duration_ticks: Option<u16>, accuracy: u8, delivery: Delivery) -> (Option<u16>, u8) {
    let duration = duration_ticks.map(|ticks| {
        u16::try_from(damage::scale(u64::from(ticks), delivery.duration_bp)).unwrap_or(u16::MAX)
    });
    let accuracy =
        u8::try_from(damage::scale(u64::from(accuracy), delivery.chance_bp)).unwrap_or(u8::MAX);
    (duration, accuracy)
}

/// Everything that changes a hit after the raw formula.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Modifiers {
    /// What the elemental table does to the damage ([`element::outcome`]).
    pub(crate) elemental: ElementPart,
    /// Critical multiplier in basis points, when the hit is critical.
    pub(crate) critical_bp: Option<u64>,
    /// A physical hit the target guarded.
    pub(crate) guarded: bool,
    pub(crate) barrier: bool,
    pub(crate) distracted: bool,
    /// The element the blow struck with, told with the damage.
    pub(crate) element: Option<Element>,
}

/// The elemental table's part in a hit that does damage.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ElementPart {
    /// No element, or none known: plain damage.
    #[default]
    Plain,
    /// Damage times this.
    Scaled(Ratio),
    /// No damage at all: the target's element beats the attack's.
    Immune,
}

impl Modifiers {
    /// The word shown over the target for the element's part.
    pub(crate) fn affinity(self) -> Option<Affinity> {
        match self.elemental {
            ElementPart::Immune => Some(Affinity::Immune),
            ElementPart::Scaled(ratio) if ratio.raises() => Some(Affinity::Weak),
            ElementPart::Scaled(ratio) if ratio.lowers() => Some(Affinity::Resist),
            ElementPart::Plain | ElementPart::Scaled(_) => None,
        }
    }
}

/// How the elemental table treats a hit of `attack` on `defender`: its part
/// in the damage, or the share the target absorbs instead.
pub(crate) fn elemental_part(
    attack: Option<Element>,
    defender: element::Attunement,
) -> Result<ElementPart, Ratio> {
    match element::outcome(attack, defender) {
        element::Outcome::Damage(ratio) if ratio == Ratio::ONE && attack.is_none() => {
            Ok(ElementPart::Plain)
        }
        element::Outcome::Damage(ratio) => Ok(ElementPart::Scaled(ratio)),
        element::Outcome::Immune => Ok(ElementPart::Immune),
        element::Outcome::Absorbed(ratio) => Err(ratio),
    }
}

/// Applies the modifiers to a raw amount: element, critical, Guard, barrier,
/// Distracted (last), then the cap. Anything not immune deals at least 1.
pub(crate) fn finish(raw: u64, m: Modifiers) -> u64 {
    let mut amount = match m.elemental {
        ElementPart::Immune => return 0,
        ElementPart::Scaled(ratio) => ratio.of(raw),
        ElementPart::Plain => raw,
    };
    if let Some(bp) = m.critical_bp {
        amount = damage::scale(amount, bp);
    }
    if m.guarded {
        amount = damage::scale(amount, HALF_BP);
    }
    if m.barrier {
        amount = damage::scale(amount, HALF_BP);
    }
    if m.distracted {
        amount = damage::scale(amount, DISTRACTED_BP);
    }
    amount.clamp(1, MAX_DAMAGE)
}

/// The statuses a Plasma blow draws from.
const PLASMA_STATUSES: [StatusKind; 4] = [
    StatusKind::Poison,
    StatusKind::Slow,
    StatusKind::Silence,
    StatusKind::Sleep,
];
/// Base chance of each Plasma status, in percent, before Luck.
const PLASMA_ACCURACY: u8 = 50;
/// How long a Plasma status lasts, in ticks (30 s).
const PLASMA_TICKS: u16 = 300;

/// Extra magical damage under a monster's Focus (no potency), in percent.
const FOCUS_BONUS_PERCENT: i64 = 30;
/// Accuracy points Blind takes.
const BLIND_ACCURACY: u16 = 50;
/// Physical damage Weakened takes, percent.
const WEAKENED_PERCENT: i64 = 20;
/// Magic Defense a Burn takes, percent.
const BURN_MAGIC_DEFENSE: i32 = 20;
/// Damage an Arcane Barrier spares, percent.
const ARCANE_BARRIER_PERCENT: u32 = 50;
/// Share of its starting max MP an Aegis save costs, percent.
const AEGIS_MP_PERCENT: u32 = 40;
/// Magic power of an electrified strike.
const ARC_POWER: u16 = 8;

/// Critical chance (and accuracy) an Eagle Eye adds.
fn eagle_eye(user: &crate::combatant::Combatant) -> u8 {
    u8::try_from(user.potency(StatusKind::EagleEye)).unwrap_or(u8::MAX)
}

#[derive(Clone, Copy)]
enum DamageKind {
    Physical,
    Magical,
}

/// One damaging hit as the effect writes it.
#[derive(Clone, Copy)]
struct Blow {
    kind: DamageKind,
    power: u16,
    element: Option<Element>,
}

impl Battle {
    pub(crate) fn apply_effect(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        effect: &Effect,
        delivery: Delivery,
        events: &mut Vec<BattleEvent>,
    ) {
        match effect {
            Effect::PhysicalDamage { power, element } => {
                let blow = Blow {
                    kind: DamageKind::Physical,
                    power: *power,
                    element: *element,
                };
                self.strike(actor, target, blow, delivery, events);
            }
            Effect::MagicalDamage { power, element } => {
                let blow = Blow {
                    kind: DamageKind::Magical,
                    power: *power,
                    element: *element,
                };
                self.strike(actor, target, blow, delivery, events);
            }
            Effect::Heal { power } => {
                let healer = &self.combatants[usize::from(actor.0)].stats;
                let amount = heal(*power, healer.level, healer.attributes.magic);
                let amount = damage::scale(amount, delivery.amount_bp).min(MAX_DAMAGE);
                self.restore_hp(target, amount, events);
            }
            Effect::RestoreHp { amount, up_to } => {
                let rolled = self.roll_restore(*amount, *up_to);
                let vitality = self.combatants[usize::from(target.0)]
                    .stats
                    .attributes
                    .vitality;
                let amount = from_item(u64::from(rolled), vitality).min(MAX_DAMAGE);
                self.restore_hp(target, amount, events);
            }
            Effect::RestoreMp { amount, up_to } => {
                let rolled = self.roll_restore(*amount, *up_to);
                self.restore_mp(target, rolled, events);
            }
            Effect::GiveMp { amount } => self.give_mp(target, *amount, events),
            Effect::Revive { .. } | Effect::Reanimate { .. }
                if self.combatants[usize::from(target.0)].has_status(StatusKind::Death) =>
            {
                // A spent spirit does not come back in this battle.
                events.push(BattleEvent::Missed { target });
            }
            Effect::Revive { hp_percent } => {
                let combatant = self.combatant_mut(target);
                let hp = u64::from(combatant.stats.max_hp) * u64::from(*hp_percent) / 100;
                combatant.hp = saturating_u32(hp).max(1);
                combatant.devoured = false;
                combatant.reset_turn();
                events.push(BattleEvent::Revived {
                    target,
                    hp: combatant.hp,
                });
            }
            Effect::ApplyStatus { .. } | Effect::ApplyRandomStatuses { .. } => {
                self.bring_status(actor, target, effect, delivery, events);
            }
            Effect::DrainMp { amount } => self.drain_mp(actor, target, *amount, events),
            Effect::Dispel { count, accuracy } => {
                self.dispel(actor, target, *count, *accuracy, events);
            }
            Effect::Identify => self.apply_status(target, StatusKind::Analyzed, None, events),
            Effect::RemoveStatus { statuses } => {
                for &status in statuses {
                    self.end_status(target, status, StatusEndReason::Cured, events);
                }
            }
            Effect::Devour => {
                let hp = self.combatants[usize::from(target.0)].hp;
                self.combatant_mut(target).devoured = true;
                self.knock_out(target, events);
                self.restore_hp(actor, u64::from(hp), events);
            }
            Effect::Steal { chance } => self.steal(actor, target, *chance, events),
            Effect::Flee => self.flee(actor, events),
            Effect::Reanimate { into } => {
                // Checked against the forms when the battle was set up.
                let Some(form) = self.forms.get(into).cloned() else {
                    return;
                };
                let side = self.combatants[usize::from(target.0)].side;
                let raised = crate::combatant::Combatant::new(target, side, form, false);
                let hp = raised.hp;
                self.combatants[usize::from(target.0)] = raised;
                self.start_waits_of(target);
                events.push(BattleEvent::Revived { target, hp });
            }
            Effect::Summon { form, up_to, count } => {
                for _ in 0..*count {
                    self.summon(actor, form, *up_to, events);
                }
            }
        }
    }

    /// `def` reaching one `target`: its effect, then its second effect when
    /// the first did not miss. A target immune to the action's category
    /// takes nothing.
    pub(crate) fn land(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        def: &ActionDef,
        delivery: Delivery,
        events: &mut Vec<BattleEvent>,
    ) {
        if def.effect.deals_damage()
            && self.combatants[usize::from(target.0)]
                .immune_to
                .contains(&def.category)
        {
            events.push(BattleEvent::Damaged {
                target,
                amount: 0,
                critical: false,
                distracted: false,
                guarded: false,
                affinity: Some(Affinity::Immune),
                element: None,
            });
            self.say_line(target, crate::setup::LineTrigger::ShrugsOff, events);
            return;
        }
        let before = events.len();
        self.apply_effect(actor, target, &def.effect, delivery, events);
        let missed = events[before..].contains(&BattleEvent::Missed { target });
        if let Some(also) = def.also.as_deref()
            && !missed
            && self.combatant(target).is_some_and(|c| !c.is_out())
        {
            self.apply_effect(actor, target, also, delivery, events);
        }
    }

    /// A spell's critical, the echo: by half the critical chance, the spell
    /// comes again for free, at half its damage or healing (more with
    /// Strength), on as many targets as it reached, drawn at random from the
    /// side it was aimed at. An echo never echoes.
    pub(crate) fn echo(
        &mut self,
        actor: CombatantId,
        def: &ActionDef,
        aimed: CombatantId,
        reached: usize,
        delivery: Delivery,
        events: &mut Vec<BattleEvent>,
    ) {
        let stats = self.combatants[usize::from(actor.0)].stats;
        let aimed_at = &self.combatants[usize::from(aimed.0)];
        let extra = self.combatants[usize::from(actor.0)].passive_sum(|p| match p {
            Passive::EchoChance { percent } => Some(*percent),
            _ => None,
        });
        let chance = (critical_chance(
            stats.attributes.luck,
            stats.level,
            aimed_at.stats.level,
            stats.equipment.critical_chance,
        ) / 2)
            .saturating_add(def.shape.critical_bonus)
            .saturating_add(u8::try_from(extra).unwrap_or(u8::MAX))
            .min(100);
        let side = aimed_at.side;
        if !self.rng.chance_percent(chance) {
            return;
        }
        let mut pool: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| c.side == side && self.is_eligible(actor, def, c.id))
            .map(|c| c.id)
            .collect();
        // Only an action that may strike one foe twice repeats a target.
        let repeats = def.target == crate::action::TargetRule::RandomEnemies;
        let mut picked = Vec::new();
        while picked.len() < reached && !pool.is_empty() {
            let count = u64::try_from(pool.len()).unwrap_or(u64::MAX);
            let index = usize::try_from(self.rng.below(count)).unwrap_or(0);
            picked.push(if repeats {
                pool[index]
            } else {
                pool.swap_remove(index)
            });
        }
        if picked.is_empty() {
            return;
        }
        events.push(BattleEvent::Echoed {
            actor,
            targets: picked.clone(),
        });
        let delivery = delivery.weakened(ECHO_BP + damage::strength_bp(stats.attributes.strength));
        for target in picked {
            self.land(actor, target, def, delivery, events);
        }
    }

    /// Where a creature `actor` calls would stand: the place of a fallen
    /// ally (the first one), or a new place at the end. `None` while `up_to`
    /// of its side already stand, or the side has no room left.
    pub(crate) fn summon_place(&self, actor: CombatantId, up_to: u8) -> Option<CombatantId> {
        let side = self.combatants[usize::from(actor.0)].side;
        let members = || self.combatants.iter().filter(|c| c.side == side);
        if members().filter(|c| !c.is_out()).count() >= usize::from(up_to) {
            return None;
        }
        if let Some(fallen) = members().find(|c| c.is_out()) {
            return Some(fallen.id);
        }
        if members().count() >= MAX_PER_SIDE {
            return None;
        }
        u8::try_from(self.combatants.len()).ok().map(CombatantId)
    }

    /// Brings the encounter's form `form` into the battle on `actor`'s side.
    fn summon(&mut self, actor: CombatantId, form: &str, up_to: u8, events: &mut Vec<BattleEvent>) {
        // Forms were checked when the battle was set up.
        let (Some(place), Some(setup)) = (self.summon_place(actor, up_to), self.forms.get(form))
        else {
            return;
        };
        let side = self.combatants[usize::from(actor.0)].side;
        let called = crate::combatant::Combatant::new(place, side, setup.clone(), false);
        if usize::from(place.0) < self.combatants.len() {
            self.combatants[usize::from(place.0)] = called;
        } else {
            self.combatants.push(called);
        }
        self.start_waits_of(place);
        events.push(BattleEvent::Summoned {
            actor,
            combatant: place,
        });
    }

    /// Takes one random item from the party's bag into the thief's hands
    /// (only enemies steal: the bag is the party's).
    fn steal(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        chance: u8,
        events: &mut Vec<BattleEvent>,
    ) {
        let thief = &self.combatants[usize::from(actor.0)];
        let held: Vec<_> = self
            .inventory
            .iter()
            .filter(|&(_, &count)| count > 0)
            .map(|(item, _)| item.clone())
            .collect();
        let robbing = thief.side == crate::ids::Side::Enemies;
        if !robbing || held.is_empty() || !self.rng.chance_percent(chance) {
            events.push(BattleEvent::Missed { target });
            return;
        }
        let kinds = u64::try_from(held.len()).unwrap_or(u64::MAX);
        let index = usize::try_from(self.rng.below(kinds)).unwrap_or(0);
        let Some(item) = held.get(index).cloned() else {
            return;
        };
        if let Some(count) = self.inventory.get_mut(&item) {
            *count -= 1;
        }
        self.combatant_mut(actor).stolen.push(item.clone());
        events.push(BattleEvent::Stole {
            actor,
            target,
            item,
        });
    }

    /// A status effect: one status, or several drawn without repeats, as
    /// `delivery` carries them.
    fn bring_status(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        effect: &Effect,
        delivery: Delivery,
        events: &mut Vec<BattleEvent>,
    ) {
        match effect {
            Effect::ApplyStatus {
                status,
                duration_ticks,
                accuracy,
                potency,
            } => {
                let (duration, accuracy) = delivered(*duration_ticks, *accuracy, delivery);
                let placement = Placement {
                    status: *status,
                    duration_ticks: duration,
                    potency: *potency,
                    by: Some(actor),
                    element: self.combatants[usize::from(actor.0)]
                        .stats
                        .equipment
                        .element,
                };
                self.inflict(actor, target, placement, accuracy, events);
            }
            Effect::ApplyRandomStatuses {
                statuses,
                count,
                duration_ticks,
                accuracy,
            } => {
                let mut pool = statuses.clone();
                for _ in 0..*count {
                    let Some(status) = self.rng.pick(&pool) else {
                        break;
                    };
                    pool.retain(|&other| other != status);
                    let (duration, accuracy) =
                        delivered(Some(*duration_ticks), *accuracy, delivery);
                    self.inflict(
                        actor,
                        target,
                        Placement::plain(status, duration),
                        accuracy,
                        events,
                    );
                }
            }
            _ => {}
        }
    }

    /// Mana Drain: MP from a foe to the user. A sturdy boss gives half, and
    /// nothing again until its firmness passes.
    fn drain_mp(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        amount: u16,
        events: &mut Vec<BattleEvent>,
    ) {
        let tick = self.tick;
        let victim = self.combatant_mut(target);
        if victim.sturdy && tick < victim.drained_until {
            events.push(BattleEvent::Missed { target });
            return;
        }
        let amount = if victim.sturdy {
            victim.drained_until = tick + crate::conditions::STURDY_TICKS;
            amount / 2
        } else {
            amount
        };
        let taken = amount.min(victim.mp);
        victim.mp -= taken;
        events.push(BattleEvent::MpDrained {
            target,
            amount: taken,
        });
        let user = self.combatant_mut(actor);
        let gained = taken.min(user.stats.max_mp - user.mp);
        user.mp += gained;
        events.push(BattleEvent::MpRestored {
            target: actor,
            amount: gained,
        });
    }

    /// Takes up to `count` buffs off a foe, the chance resisted by Luck.
    fn dispel(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        count: u8,
        accuracy: u8,
        events: &mut Vec<BattleEvent>,
    ) {
        let defender = &self.combatants[usize::from(target.0)];
        let hostile = defender.side != self.combatants[usize::from(actor.0)].side;
        let chance = crate::damage::status_chance(accuracy, defender.stats.attributes.luck);
        if hostile && !self.rng.chance_percent(chance) {
            events.push(BattleEvent::Missed { target });
            return;
        }
        let buffs: Vec<StatusKind> = defender
            .statuses
            .iter()
            .map(|s| s.kind)
            .filter(|k| !k.is_harmful() && *k != StatusKind::Analyzed)
            .take(usize::from(count))
            .collect();
        for buff in buffs {
            self.end_status(target, buff, StatusEndReason::Dispelled, events);
        }
    }

    /// MP a spell hands over: exactly `amount` (the Spirit bonus is an
    /// item's).
    fn give_mp(&mut self, target: CombatantId, amount: u16, events: &mut Vec<BattleEvent>) {
        let combatant = self.combatant_mut(target);
        let given = amount.min(combatant.stats.max_mp - combatant.mp);
        combatant.mp += given;
        events.push(BattleEvent::MpRestored {
            target,
            amount: given,
        });
    }

    /// A potion's roll: from `amount` to `up_to`, evenly.
    fn roll_restore(&mut self, amount: u16, up_to: Option<u16>) -> u16 {
        let (least, most) = crate::action::restore_range(amount, up_to);
        let extra = self.rng.below(u64::from(most - least) + 1);
        least.saturating_add(u16::try_from(extra).unwrap_or(0))
    }

    /// MP an item restores: more with the target's Spirit.
    pub(crate) fn restore_mp(
        &mut self,
        target: CombatantId,
        amount: u16,
        events: &mut Vec<BattleEvent>,
    ) {
        let combatant = self.combatant_mut(target);
        let amount = from_item(u64::from(amount), combatant.stats.attributes.spirit);
        let amount = u16::try_from(amount.min(MAX_DAMAGE)).unwrap_or(u16::MAX);
        let restored = amount.min(combatant.stats.max_mp - combatant.mp);
        combatant.mp += restored;
        events.push(BattleEvent::MpRestored {
            target,
            amount: restored,
        });
    }

    fn strike(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        blow: Blow,
        delivery: Delivery,
        events: &mut Vec<BattleEvent>,
    ) {
        let physical = matches!(blow.kind, DamageKind::Physical);
        let element = self.blow_element(actor, blow, delivery);
        let attacker = self.combatants[usize::from(actor.0)].stats;
        let defender = &self.combatants[usize::from(target.0)];
        let defender_level = defender.stats.level;

        let attack = self.combatants[usize::from(actor.0)].blow_attack(physical, delivery.melee);
        let ignore = if physical {
            delivery
                .ignore_defense
                .saturating_add(attacker.equipment.ignore_defense)
                .min(100)
        } else {
            delivery.ignore_defense
        };
        let defense = self.defense_of(target, physical, ignore);
        let raw = after_defense(attack, blow.power, defense);
        let barrier_kind = if physical {
            StatusKind::Barrier
        } else {
            StatusKind::MagicBarrier
        };
        let guard = (physical && !delivery.pierce)
            .then(|| defender.guard_base())
            .flatten();
        let elemental = elemental_part(element, defender.element);
        let mut modifiers = Modifiers {
            elemental: elemental.unwrap_or_default(),
            critical_bp: None,
            guarded: false,
            barrier: !delivery.pierce && defender.has_status(barrier_kind),
            distracted: defender.has_status(StatusKind::Distracted),
            element,
        };

        if physical && !delivery.sure_hit && !self.lands(actor, target, modifiers.distracted) {
            events.push(BattleEvent::Missed { target });
            return;
        }

        let bonus = self.damage_bonus(actor, target, physical, element);
        let raw = damage::scale(raw * bonus / 100, delivery.amount_bp);
        let raw = if physical && !delivery.ignore_size {
            raw * u64::from(self.size_multiplier(actor, target)) / 100
        } else {
            raw
        };
        let raw = if delivery.weakness_bonus > 0 && modifiers.affinity() == Some(Affinity::Weak) {
            raw * (100 + u64::from(delivery.weakness_bonus)) / 100
        } else {
            raw
        };
        let raw = with_variance(raw, self.rng.below(256));
        // The same element: the target drinks it in.
        if let Err(share) = elemental {
            self.restore_hp(target, share.of(raw).clamp(1, MAX_DAMAGE), events);
            return;
        }
        if physical {
            let user = &self.combatants[usize::from(actor.0)];
            let chance = critical_chance(
                attacker.attributes.luck,
                attacker.level,
                defender_level,
                attacker.equipment.critical_chance,
            )
            .saturating_add(delivery.critical_bonus)
            .saturating_add(eagle_eye(user));
            if self.rng.chance_percent(chance) {
                modifiers.critical_bp = Some(
                    CRITICAL_BP
                        + u64::from(attacker.equipment.critical_damage)
                        + damage::strength_bp(attacker.attributes.strength),
                );
            }
            modifiers.guarded = guard.is_some_and(|chance| self.rng.chance_percent(chance));
        }

        let mut amount = finish(raw, modifiers);
        if amount > 0 {
            let cut = self.damage_cut(target, element);
            amount = (amount * u64::from(100 - cut) / 100).max(1);
        }
        if !delivery.secondary
            && self.combatants[usize::from(target.0)].has_status(StatusKind::Freeze)
        {
            amount = self.shatter(actor, target, amount, events);
        }
        let critical = modifiers.critical_bp.is_some();
        let (victim, dealt) = self.receive(target, amount, critical, modifiers, events);
        if dealt == 0 {
            return;
        }
        if !delivery.secondary {
            self.react(actor, target, victim, dealt, physical, events);
        }
        if let Some(element) = element {
            self.after_elemental_hit(actor, target, element, dealt, events);
        }
    }

    /// The element a blow strikes with: its own; else, for a plain physical
    /// blow or one made with the weapon's element, the weapon's (or
    /// ammunition's); else Holy under a Sacred Weapon.
    fn blow_element(&self, actor: CombatantId, blow: Blow, delivery: Delivery) -> Option<Element> {
        let user = &self.combatants[usize::from(actor.0)];
        let weapon = user.stats.equipment.element;
        let plain_physical = matches!(blow.kind, DamageKind::Physical) && blow.element.is_none();
        if delivery.weapon_element {
            return weapon.or(blow.element);
        }
        if !plain_physical {
            return blow.element;
        }
        weapon.or_else(|| {
            user.has_status(StatusKind::SacredWeapon)
                .then_some(Element::Holy)
        })
    }

    /// Whether a physical blow lands: accuracy (an Eagle Eye adds, Blind
    /// takes 50) against evasion (a Light Step adds). A target that cannot
    /// move does not evade.
    fn lands(&mut self, actor: CombatantId, target: CombatantId, distracted: bool) -> bool {
        let user = &self.combatants[usize::from(actor.0)];
        let defender = &self.combatants[usize::from(target.0)];
        let still = distracted
            || [StatusKind::Sleep, StatusKind::Stun, StatusKind::Freeze]
                .into_iter()
                .any(|k| defender.has_status(k));
        if still {
            return true;
        }
        let mut accuracy =
            u16::from(user.stats.equipment.weapon_accuracy) + u16::from(eagle_eye(user));
        if user.has_status(StatusKind::Blind) {
            accuracy = accuracy.saturating_sub(BLIND_ACCURACY);
        }
        let evasion =
            u16::from(defender.stats.equipment.evasion) + defender.potency(StatusKind::LightStep);
        let chance = hit_chance(
            u8::try_from(accuracy.min(255)).unwrap_or(u8::MAX),
            user.stats.attributes.dexterity,
            defender.stats.attributes.agility,
            u8::try_from(evasion.min(100)).unwrap_or(100),
        );
        self.rng.chance_percent(chance)
    }

    /// The target's Defense (or Magic Defense) against this blow: its
    /// passives and buffs raise it, Break and Burn lower it, and the blow may
    /// ignore a share.
    pub(crate) fn defense_of(&self, target: CombatantId, physical: bool, ignore: u8) -> u16 {
        let defender = &self.combatants[usize::from(target.0)];
        let base = if physical {
            defender.stats.defense()
        } else {
            defender.stats.magic_defense()
        };
        let low_hp = defender.hp_percent() < 50;
        let mut percent: i32 = 100
            + i32::from(defender.potency(StatusKind::Fortress))
            + i32::from(defender.passive_sum(|p| match p {
                Passive::Toughness {
                    defense,
                    magic_defense,
                } => Some(if physical { *defense } else { *magic_defense }),
                Passive::Martyrdom { percent } if low_hp => Some(*percent),
                _ => None,
            }));
        if physical {
            let stacks = defender.status(StatusKind::Break).map_or(0, |s| s.stacks);
            percent -= i32::from(stacks) * i32::from(crate::conditions::BREAK_PERCENT);
        } else if defender.has_status(StatusKind::Burn) {
            percent -= BURN_MAGIC_DEFENSE;
        }
        let percent =
            u32::try_from(percent.max(0)).unwrap_or(0) * (100 - u32::from(ignore.min(100))) / 100;
        u16::try_from(u32::from(base) * percent / 100)
            .unwrap_or(u16::MAX)
            .min(crate::stats::MAX_DEFENSE)
    }

    /// Percent of the plain damage the attacker deals, from its side: the
    /// element's boost, its buffs and passives, and marks on the target.
    fn damage_bonus(
        &self,
        actor: CombatantId,
        target: CombatantId,
        physical: bool,
        element: Option<Element>,
    ) -> u64 {
        let user = &self.combatants[usize::from(actor.0)];
        let defender = &self.combatants[usize::from(target.0)];
        let mut bonus: i64 = 100;
        if let Some(e) = element {
            bonus += i64::from(user.element_boost.get(&e).copied().unwrap_or(0));
            if defender
                .status(StatusKind::ElementalSeal)
                .is_some_and(|s| s.element == Some(e))
            {
                bonus += i64::from(defender.potency(StatusKind::ElementalSeal));
            }
        }
        bonus += i64::from(user.potency(StatusKind::SteadyAim));
        if physical {
            bonus += i64::from(user.stats.equipment.damage_percent);
            bonus += i64::from(user.potency(StatusKind::BattleCry));
            if user.has_status(StatusKind::SacredWeapon) && element == Some(Element::Holy) {
                bonus += i64::from(user.potency(StatusKind::SacredWeapon));
            }
            if user.has_status(StatusKind::Weakened) {
                bonus -= WEAKENED_PERCENT;
            }
        } else if user.has_status(StatusKind::Focus) {
            let focus = user.potency(StatusKind::Focus);
            bonus += if focus == 0 {
                FOCUS_BONUS_PERCENT
            } else {
                i64::from(focus)
            };
        }
        let afflicted = defender.statuses.iter().any(|s| s.kind.is_harmful());
        bonus += i64::from(user.passive_sum(|p| match p {
            Passive::DamageVsAfflicted { percent } if afflicted => Some(*percent),
            Passive::DamageVsElement { element, percent }
                if defender.element.kind == Some(*element) =>
            {
                Some(*percent)
            }
            Passive::StatusBoost { status, percent }
                if *status != StatusKind::Burn && defender.has_status(*status) =>
            {
                Some(*percent)
            }
            _ => None,
        }));
        u64::try_from(bonus.max(0)).unwrap_or(0)
    }

    /// Percent of a blow the target is spared, from its side: barriers it
    /// raised, an oath, a ward against the element, a Paladin's aura over
    /// it. At most 90%.
    /// A Burn pulse: `potency` of Fire damage, softened by Magic Defense
    /// like a spell ([`damage::soften`], the Burn's own −20% counted), then the elemental table (a weakness takes more, a
    /// resistance less, a Fire or Lava body nothing or drinks it in), a Magic
    /// Barrier and what cuts Fire damage. A secondary blow: it sets nothing
    /// off.
    pub(crate) fn burn(
        &mut self,
        target: CombatantId,
        potency: u16,
        events: &mut Vec<BattleEvent>,
    ) {
        let magic_defense = self.defense_of(target, false, 0);
        let defender = &self.combatants[usize::from(target.0)];
        let raw = damage::soften(u64::from(potency), magic_defense).max(1);
        let elemental = match elemental_part(Some(Element::Fire), defender.element) {
            Ok(part) => part,
            Err(share) => {
                self.restore_hp(target, share.of(raw).clamp(1, MAX_DAMAGE), events);
                return;
            }
        };
        let modifiers = Modifiers {
            elemental,
            barrier: defender.has_status(StatusKind::MagicBarrier),
            ..Modifiers::default()
        };
        let mut amount = finish(raw, modifiers);
        if amount > 0 {
            let cut = self.damage_cut(target, Some(Element::Fire));
            amount = (amount * u64::from(100 - cut) / 100).max(1);
        }
        let combatant = self.combatant_mut(target);
        let lost = saturating_u32(amount).min(combatant.hp);
        combatant.hp -= lost;
        events.push(BattleEvent::BurnDamaged {
            target,
            amount: lost,
            affinity: modifiers.affinity(),
        });
        if combatant.hp == 0 {
            self.knock_out(target, events);
        }
    }

    fn damage_cut(&self, target: CombatantId, element: Option<Element>) -> u8 {
        let defender = &self.combatants[usize::from(target.0)];
        let mut cut = u32::from(defender.potency(StatusKind::UnbreakableOath));
        if defender.has_status(StatusKind::ArcaneBarrier) {
            cut += ARCANE_BARRIER_PERCENT;
        }
        cut += u32::from(defender.passive_sum(|p| match p {
            Passive::ElementWard {
                element: e,
                percent,
            } if element == Some(*e) => Some(*percent),
            _ => None,
        }));
        let aura = self
            .combatants
            .iter()
            .filter(|c| c.side == defender.side && c.id != target && !c.is_out())
            .map(|c| {
                c.passive_sum(|p| match p {
                    Passive::ProtectiveAura { percent } => Some(*percent),
                    _ => None,
                })
            })
            .max()
            .unwrap_or(0);
        cut += u32::from(aura);
        u8::try_from(cut.min(90)).unwrap_or(90)
    }

    /// The size multiplier of the attacker's weapon on the target, with its
    /// Size Reading.
    fn size_multiplier(&self, actor: CombatantId, target: CombatantId) -> u8 {
        let user = &self.combatants[usize::from(actor.0)];
        let relief = user.passive_sum(|p| match p {
            Passive::SizeReading { points } => Some(*points),
            _ => None,
        });
        crate::size::size_percent(
            user.stats.equipment.weapon,
            self.combatants[usize::from(target.0)].size,
            u8::try_from(relief).unwrap_or(u8::MAX),
        )
    }

    /// A frozen target shatters: this blow deals triple (more with a Glacial
    /// Heart), and the ice is gone.
    fn shatter(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        amount: u64,
        events: &mut Vec<BattleEvent>,
    ) -> u64 {
        let user = &self.combatants[usize::from(actor.0)];
        let heart = user.passive_sum(|p| match p {
            Passive::StatusBoost {
                status: StatusKind::Freeze,
                percent,
            } => Some(*percent),
            _ => None,
        });
        self.end_status(target, StatusKind::Freeze, StatusEndReason::Hit, events);
        (amount * 3 * (100 + u64::from(heart)) / 100).min(MAX_DAMAGE)
    }

    /// Damage reaching `target`: a Redemption sends it to the Paladin (its
    /// share softened), an Aegis spares a killing blow. Returns who took it
    /// and how much.
    fn receive(
        &mut self,
        target: CombatantId,
        amount: u64,
        critical: bool,
        modifiers: Modifiers,
        events: &mut Vec<BattleEvent>,
    ) -> (CombatantId, u32) {
        let mut victim = target;
        let mut amount = amount;
        let redeemed = self.combatants[usize::from(target.0)]
            .status(StatusKind::Redemption)
            .copied();
        if let Some(redemption) = redeemed
            && let Some(paladin) = redemption.by
            && paladin != target
            && self.combatant(paladin).is_some_and(|c| !c.is_out())
        {
            victim = paladin;
            amount = amount * u64::from(100 - redemption.potency.min(100)) / 100;
        }
        let amount = self.spare(victim, amount, events);
        (
            victim,
            self.take_damage(victim, amount, critical, modifiers, events),
        )
    }

    /// An Aegis spares a killing blow: 1 HP left, every later blow of the
    /// same action deals 0, and max MP drops by 40% of what it began with
    /// (none left: Death).
    fn spare(&mut self, victim: CombatantId, amount: u64, events: &mut Vec<BattleEvent>) -> u64 {
        if self.spared.contains(&victim) {
            return 0;
        }
        let combatant = &self.combatants[usize::from(victim.0)];
        if !combatant.has_status(StatusKind::Aegis) || amount < u64::from(combatant.hp) {
            return amount;
        }
        let left = u64::from(combatant.hp.saturating_sub(1));
        self.end_status(victim, StatusKind::Aegis, StatusEndReason::Spent, events);
        self.spared.push(victim);
        let combatant = self.combatant_mut(victim);
        let cost = u16::try_from(u32::from(combatant.initial_max_mp) * AEGIS_MP_PERCENT / 100)
            .unwrap_or(u16::MAX);
        let taken = cost.min(combatant.stats.max_mp);
        combatant.stats.max_mp -= taken;
        combatant.mp = combatant.mp.min(combatant.stats.max_mp);
        events.push(BattleEvent::MaxMpLost {
            target: victim,
            amount: taken,
        });
        if combatant.stats.max_mp == 0 {
            self.apply_status(victim, StatusKind::Death, None, events);
            return u64::from(self.combatants[usize::from(victim.0)].hp);
        }
        left
    }

    /// What a landed blow sets off: a Reflecting Shield (only on a blow aimed
    /// at its bearer), a counterattack, an electrified strike, a Shadow Bind
    /// share. These are secondary blows and set off nothing more.
    fn react(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        victim: CombatantId,
        dealt: u32,
        physical: bool,
        events: &mut Vec<BattleEvent>,
    ) {
        let blow = self.blow_index;
        self.blow_index += 1;
        let defender = &self.combatants[usize::from(target.0)];
        let reflect = defender.potency(StatusKind::ReflectShield);
        if victim == target && reflect > 0 && self.combatant(actor).is_some_and(|c| !c.is_out()) {
            let back = u64::from(dealt) * u64::from(reflect) / 100;
            self.receive(actor, back.max(1), false, Modifiers::default(), events);
        }
        let counter = self.combatants[usize::from(target.0)].passive_sum(|p| match p {
            Passive::Counterattack { percent } => Some(*percent),
            _ => None,
        });
        let standing = |b: &Self, id: CombatantId| b.combatant(id).is_some_and(|c| !c.is_out());
        if physical
            && counter > 0
            && victim == target
            && standing(self, target)
            && standing(self, actor)
            && self
                .rng
                .chance_percent(u8::try_from(counter).unwrap_or(100))
        {
            let attack = self.combatants[usize::from(target.0)].attack.clone();
            if let Some(def) = self.def_of(target, &attack).cloned() {
                let delivery = Delivery {
                    melee: def.melee,
                    ..Delivery::secondary()
                };
                self.apply_effect(target, actor, &def.effect, delivery, events);
            }
        }
        self.electric_arc(target, events);
        self.share_bind(target, dealt, blow, events);
    }

    /// An electrified target sends a Lightning strike, by the Magic of
    /// whoever electrified it, at another of its side.
    fn electric_arc(&mut self, target: CombatantId, events: &mut Vec<BattleEvent>) {
        let Some(by) = self.combatants[usize::from(target.0)]
            .status(StatusKind::Electrified)
            .and_then(|s| s.by)
        else {
            return;
        };
        let side = self.combatants[usize::from(target.0)].side;
        let others: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| c.side == side && c.id != target && !c.is_out())
            .map(|c| c.id)
            .collect();
        let Some(struck) = self.rng.pick(&others) else {
            return;
        };
        let boost = self.combatants[usize::from(by.0)].passive_sum(|p| match p {
            Passive::StatusBoost {
                status: StatusKind::Electrified,
                percent,
            } => Some(*percent),
            _ => None,
        });
        let delivery = Delivery {
            amount_bp: FULL_BP * (100 + u64::from(boost)) / 100,
            ..Delivery::secondary()
        };
        let arc = Blow {
            kind: DamageKind::Magical,
            power: ARC_POWER,
            element: Some(Element::Lightning),
        };
        self.strike(by, struck, arc, delivery, events);
    }

    /// Damage dealt to a shadow-bound target reaches every other bound one
    /// at its share, 10% less for each earlier blow of the same action.
    fn share_bind(
        &mut self,
        target: CombatantId,
        dealt: u32,
        blow: u8,
        events: &mut Vec<BattleEvent>,
    ) {
        let Some(share) = self.combatants[usize::from(target.0)]
            .status(StatusKind::ShadowBind)
            .map(|s| s.potency)
        else {
            return;
        };
        let share = share.saturating_sub(10 * u16::from(blow));
        if share == 0 {
            return;
        }
        let bound: Vec<CombatantId> = self
            .combatants
            .iter()
            .filter(|c| c.id != target && !c.is_out() && c.has_status(StatusKind::ShadowBind))
            .map(|c| c.id)
            .collect();
        let amount = (u64::from(dealt) * u64::from(share) / 100).max(1);
        for other in bound {
            self.receive(other, amount, false, Modifiers::default(), events);
        }
    }

    /// What a tier 3 blow does besides its damage: Life heals the striker,
    /// Gravity takes Agility (Timeless at 0), Death takes MP and max MP
    /// (Death at 0), Plasma brings statuses. Blows have no level: the
    /// striker's own element level sets how strong this is (tier 3 belongs
    /// to rare monsters and bosses, who are of that element).
    fn after_elemental_hit(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        element: Element,
        dealt: u32,
        events: &mut Vec<BattleEvent>,
    ) {
        let level = self.combatants[usize::from(actor.0)].element.level;
        let weighted = u64::from(dealt) * drain_weight(level);
        match element {
            Element::Life => {
                self.restore_hp(actor, life_drain(u64::from(dealt), level), events);
            }
            Element::Gravity => {
                let combatant = self.combatant_mut(target);
                let before = combatant.gravity_taken / GRAVITY_UNIT;
                combatant.gravity_taken += weighted;
                let lost = combatant.gravity_taken / GRAVITY_UNIT - before;
                let agility = &mut combatant.stats.attributes.agility;
                let taken = u16::try_from(lost).unwrap_or(u16::MAX).min(*agility);
                *agility -= taken;
                let spent = *agility == 0;
                if taken > 0 {
                    events.push(BattleEvent::AgilityLost {
                        target,
                        amount: taken,
                    });
                }
                if spent && !self.combatants[usize::from(target.0)].has_status(StatusKind::Timeless)
                {
                    self.apply_status(target, StatusKind::Timeless, None, events);
                }
            }
            Element::Death => {
                let combatant = self.combatant_mut(target);
                let before = combatant.death_taken / DEATH_UNIT;
                combatant.death_taken += weighted;
                let lost = combatant.death_taken / DEATH_UNIT - before;
                let taken = u16::try_from(lost)
                    .unwrap_or(u16::MAX)
                    .min(combatant.stats.max_mp);
                combatant.stats.max_mp -= taken;
                combatant.mp = combatant
                    .mp
                    .saturating_sub(taken)
                    .min(combatant.stats.max_mp);
                let spent = combatant.stats.max_mp == 0;
                if taken > 0 {
                    events.push(BattleEvent::MaxMpLost {
                        target,
                        amount: taken,
                    });
                }
                let target_now = &self.combatants[usize::from(target.0)];
                if spent && !target_now.has_status(StatusKind::Death) {
                    let standing = !target_now.is_out();
                    self.apply_status(target, StatusKind::Death, None, events);
                    if standing {
                        self.knock_out(target, events);
                    }
                }
            }
            Element::Plasma => self.plasma(actor, target, level, events),
            _ => {}
        }
    }

    /// A Plasma blow's statuses: as many as the striker's element `level`,
    /// drawn without repeats, each resisted by Luck (the striker's helps).
    fn plasma(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        level: crate::element::ElementLevel,
        events: &mut Vec<BattleEvent>,
    ) {
        let mut pool = PLASMA_STATUSES.to_vec();
        for _ in 0..level.get() {
            if pool.is_empty() || self.combatants[usize::from(target.0)].is_out() {
                return;
            }
            let draw = u64::try_from(pool.len()).unwrap_or(u64::MAX);
            let status = pool.remove(usize::try_from(self.rng.below(draw)).unwrap_or(0));
            let defender = &self.combatants[usize::from(target.0)];
            if !defender.status_immunities.contains(&status) {
                let chance = plasma_status_chance(
                    PLASMA_ACCURACY,
                    self.combatants[usize::from(actor.0)].stats.attributes.luck,
                    defender.stats.attributes.luck,
                );
                if !self.rng.chance_percent(chance) {
                    events.push(BattleEvent::StatusResisted { target, status });
                    continue;
                }
            }
            self.apply_status(target, status, Some(PLASMA_TICKS), events);
        }
    }

    /// HP loss from an action, and everything a hit triggers: Distracted and
    /// Sleep end, a knockout at 0 HP. Returns the HP lost.
    fn take_damage(
        &mut self,
        target: CombatantId,
        amount: u64,
        critical: bool,
        modifiers: Modifiers,
        events: &mut Vec<BattleEvent>,
    ) -> u32 {
        let combatant = self.combatant_mut(target);
        let lost = saturating_u32(amount).min(combatant.hp);
        combatant.hp -= lost;
        events.push(BattleEvent::Damaged {
            target,
            amount: lost,
            critical,
            distracted: modifiers.distracted && amount > 0,
            guarded: modifiers.guarded && amount > 0,
            affinity: modifiers.affinity(),
            element: modifiers.element,
        });
        if amount == 0 {
            return 0;
        }

        let down = combatant.hp == 0;
        for status in [StatusKind::Distracted, StatusKind::Sleep] {
            self.end_status(target, status, StatusEndReason::Hit, events);
        }

        if down {
            self.knock_out(target, events);
        } else {
            self.offer_escape(target, events);
        }
        lost
    }

    /// HP restored, more with a Blessed Vigor, half while Bleeding.
    fn restore_hp(&mut self, target: CombatantId, amount: u64, events: &mut Vec<BattleEvent>) {
        let combatant = self.combatant_mut(target);
        let more = combatant.passive_sum(|p| match p {
            Passive::HealReceived { percent } => Some(*percent),
            _ => None,
        });
        let mut amount = amount * (100 + u64::from(more)) / 100;
        if combatant.has_status(StatusKind::Bleeding) {
            amount /= 2;
        }
        let missing = combatant.stats.max_hp - combatant.hp;
        let restored = saturating_u32(amount).min(missing);
        combatant.hp += restored;
        events.push(BattleEvent::Healed {
            target,
            amount: restored,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PartyControl;
    use crate::test_support::{catalog_setup, fighter};

    fn battle() -> Battle {
        let setup = catalog_setup(vec![fighter("hero")], vec![fighter("wolf")]);
        Battle::new(setup, 9, PartyControl::Player).unwrap()
    }

    fn fire(battle: &Battle) -> ActionDef {
        battle.actions[&crate::ids::ActionId::new("fire")].clone()
    }

    #[test]
    fn a_spell_echoes_on_half_its_critical_chance_at_half_strength() {
        let mut battle = battle();
        // Luck 255 at an even level: 63% critical, so 31% of the spells echo.
        battle.combatant_mut(HERO).stats.attributes.luck = 255;
        battle.combatant_mut(HERO).stats.attributes.strength = 1;
        let fire = fire(&battle);
        let mut echoes = 0;

        for _ in 0..200 {
            let mut events = Vec::new();
            battle.echo(HERO, &fire, WOLF, 1, Delivery::default(), &mut events);
            if let [
                BattleEvent::Echoed { targets, .. },
                BattleEvent::Damaged { amount, .. },
            ] = &events[..]
            {
                echoes += 1;
                assert_eq!(targets, &vec![WOLF]);
                let full = Delivery::default();
                let mut plain = Vec::new();
                battle.land(HERO, WOLF, &fire, full, &mut plain);
                let Some(BattleEvent::Damaged { amount: whole, .. }) = plain.first() else {
                    panic!("fire did no damage");
                };
                assert!(*amount < *whole, "an echo hits softer: {amount} vs {whole}");
            }
            battle.combatant_mut(WOLF).hp = 300;
        }
        assert!((40..=85).contains(&echoes), "{echoes} echoes in 200");
    }

    #[test]
    fn strength_strengthens_an_echo_and_a_critical() {
        assert_eq!(Delivery::default().weakened(ECHO_BP).amount_bp, 5_000);
        let strong = ECHO_BP + damage::strength_bp(255);
        assert_eq!(Delivery::default().weakened(strong).amount_bp, 7_500);
        assert_eq!(CRITICAL_BP + damage::strength_bp(255), 15_500);
    }

    #[test]
    fn a_secondary_attribute_adds_1_percent_every_5_points() {
        let mut def = fire(&battle());
        def.secondary = Some(crate::action::Secondary {
            attribute: crate::action::Attribute::Vitality,
            boosts: Boosted::Damage,
        });
        let mut attributes = crate::test_support::stats(10, 50).attributes;
        attributes.vitality = 100;

        assert_eq!(Delivery::of(&def, &attributes).amount_bp, 12_000);
        def.secondary = Some(crate::action::Secondary {
            attribute: crate::action::Attribute::Luck,
            boosts: Boosted::Chance,
        });
        let delivery = Delivery::of(&def, &attributes);
        assert_eq!((delivery.amount_bp, delivery.chance_bp), (FULL_BP, 10_200));
    }

    #[test]
    fn revivals_and_summons_never_echo() {
        assert!(Effect::Heal { power: 2 }.echoes());
        assert!(!Effect::Revive { hp_percent: 50 }.echoes());
        assert!(!Effect::Devour.echoes());
    }

    #[test]
    fn modifiers_apply_in_order_and_distracted_multiplies_last() {
        let critical = Modifiers {
            critical_bp: Some(CRITICAL_BP),
            ..Modifiers::default()
        };
        let critical_and_distracted = Modifiers {
            distracted: true,
            ..critical
        };

        assert_eq!(finish(1000, critical), 1300);
        assert_eq!(finish(1000, critical_and_distracted), 1950);
    }

    #[test]
    fn guard_and_barrier_each_halve() {
        let both = Modifiers {
            guarded: true,
            barrier: true,
            ..Modifiers::default()
        };

        assert_eq!(finish(1000, both), 250);
    }

    #[test]
    fn the_elemental_table_multiplies_or_cancels() {
        let with = |num, den| Modifiers {
            elemental: ElementPart::Scaled(Ratio { num, den }),
            ..Modifiers::default()
        };

        assert_eq!(finish(1000, with(2, 1)), 2000);
        assert_eq!(with(2, 1).affinity(), Some(Affinity::Weak));
        assert_eq!(finish(1000, with(1, 2)), 500);
        assert_eq!(with(1, 2).affinity(), Some(Affinity::Resist));
        let immune = Modifiers {
            elemental: ElementPart::Immune,
            ..Modifiers::default()
        };
        assert_eq!(finish(1000, immune), 0);
        assert_eq!(immune.affinity(), Some(Affinity::Immune));
    }

    #[test]
    fn damage_is_capped_at_9999_and_at_least_1() {
        assert_eq!(finish(50_000, Modifiers::default()), 9999);
        assert_eq!(finish(0, Modifiers::default()), 1);
    }

    #[test]
    fn a_hit_wakes_a_sleeping_target() {
        let mut battle = battle();
        let hero = CombatantId(0);
        let mut events = Vec::new();
        battle.apply_status(hero, StatusKind::Sleep, Some(100), &mut events);

        battle.take_damage(hero, 30, false, Modifiers::default(), &mut events);

        assert!(
            !battle
                .combatant(hero)
                .unwrap()
                .has_status(StatusKind::Sleep)
        );
    }

    #[test]
    fn haste_replaces_slow() {
        let mut battle = battle();
        let hero = CombatantId(0);
        let mut events = Vec::new();

        battle.apply_status(hero, StatusKind::Slow, Some(100), &mut events);
        battle.apply_status(hero, StatusKind::Haste, Some(100), &mut events);

        let statuses: Vec<_> = battle
            .combatant(hero)
            .unwrap()
            .statuses()
            .map(|(kind, _)| kind)
            .collect();
        assert_eq!(statuses, vec![StatusKind::Haste]);
    }

    #[test]
    fn immune_targets_resist_statuses() {
        let mut battle = battle();
        let wolf = CombatantId(1);
        battle
            .combatant_mut(wolf)
            .status_immunities
            .push(StatusKind::Sleep);
        let mut events = Vec::new();

        battle.apply_status(wolf, StatusKind::Sleep, Some(100), &mut events);

        assert_eq!(
            events,
            vec![BattleEvent::StatusImmune {
                target: wolf,
                status: StatusKind::Sleep
            }]
        );
    }

    #[test]
    fn a_distracted_target_cannot_evade() {
        let mut battle = battle();
        let wolf = CombatantId(1);
        battle.combatant_mut(wolf).stats.equipment.evasion = 100;
        battle
            .combatant_mut(wolf)
            .statuses
            .push(crate::status::ActiveStatus::new(
                StatusKind::Distracted,
                None,
            ));
        let mut events = Vec::new();

        battle.strike(
            CombatantId(0),
            wolf,
            Blow {
                kind: DamageKind::Physical,
                power: 16,
                element: None,
            },
            Delivery::default(),
            &mut events,
        );

        assert!(matches!(
            events.first(),
            Some(BattleEvent::Damaged {
                distracted: true,
                ..
            })
        ));
    }

    #[test]
    fn evasion_makes_physical_attacks_miss_but_not_spells() {
        let mut battle = battle();
        let wolf = CombatantId(1);
        battle.combatant_mut(wolf).stats.equipment.evasion = 100;
        let mut physical_misses = 0;
        let mut spell_misses = 0;

        for _ in 0..200 {
            let mut events = Vec::new();
            battle.strike(
                CombatantId(0),
                wolf,
                Blow {
                    kind: DamageKind::Physical,
                    power: 1,
                    element: None,
                },
                Delivery::default(),
                &mut events,
            );
            physical_misses += usize::from(matches!(events[..], [BattleEvent::Missed { .. }]));
            events.clear();
            battle.strike(
                CombatantId(0),
                wolf,
                Blow {
                    kind: DamageKind::Magical,
                    power: 1,
                    element: None,
                },
                Delivery::default(),
                &mut events,
            );
            spell_misses += usize::from(matches!(events[..], [BattleEvent::Missed { .. }]));
            battle.combatant_mut(wolf).hp = 300;
        }

        // Evasion 100 leaves the 25% hit floor: about 150 misses out of 200.
        assert!(
            (120..=180).contains(&physical_misses),
            "{physical_misses} misses"
        );
        assert_eq!(spell_misses, 0);
    }

    #[test]
    fn hostile_statuses_can_be_resisted_but_buffs_always_land() {
        let mut battle = battle();
        let (hero, wolf) = (CombatantId(0), CombatantId(1));
        battle.combatant_mut(wolf).stats.attributes.luck = 255; // 5% floor
        let mut events = Vec::new();

        for _ in 0..20 {
            battle.inflict(
                hero,
                wolf,
                Placement::plain(StatusKind::Silence, Some(10)),
                10,
                &mut events,
            );
        }
        battle.inflict(
            hero,
            hero,
            Placement::plain(StatusKind::Haste, Some(100)),
            1,
            &mut events,
        );

        let resisted = events
            .iter()
            .filter(|e| matches!(e, BattleEvent::StatusResisted { .. }))
            .count();
        assert!(resisted >= 15, "{resisted} resisted");
        assert!(
            battle
                .combatant(hero)
                .unwrap()
                .has_status(StatusKind::Haste)
        );
    }

    fn blow(kind: Element, power: u16) -> Effect {
        Effect::MagicalDamage {
            power,
            element: Some(kind),
        }
    }

    /// Makes `id` of `kind` at the highest level.
    fn of_level_4(battle: &mut Battle, id: CombatantId, kind: Element) {
        battle.combatant_mut(id).element = crate::element::Attunement {
            kind: Some(kind),
            level: crate::element::ElementLevel::MAX,
        };
    }

    const HERO: CombatantId = CombatantId(0);
    const WOLF: CombatantId = CombatantId(1);

    #[test]
    fn a_plain_blow_does_nothing_to_a_ghost() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).element = crate::test_support::attuned(Element::Ghost);
        let mut events = Vec::new();

        battle.apply_effect(
            HERO,
            WOLF,
            &Effect::MagicalDamage {
                power: 8,
                element: None,
            },
            Delivery::default(),
            &mut events,
        );

        assert_eq!(battle.combatant(WOLF).unwrap().hp(), 300);
        assert!(matches!(
            events[..],
            [BattleEvent::Damaged {
                amount: 0,
                affinity: Some(Affinity::Immune),
                ..
            }]
        ));
    }

    #[test]
    fn the_same_element_heals_instead_of_hurting() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).element = crate::test_support::attuned(Element::Fire);
        battle.combatant_mut(WOLF).hp = 100;
        let mut events = Vec::new();

        battle.apply_effect(
            HERO,
            WOLF,
            &blow(Element::Fire, 8),
            Delivery::default(),
            &mut events,
        );

        assert!(battle.combatant(WOLF).unwrap().hp() > 100);
        assert!(matches!(
            events[..],
            [BattleEvent::Healed { target: WOLF, .. }]
        ));
    }

    #[test]
    fn a_life_blow_heals_its_striker_beyond_the_damage_cap() {
        let mut battle = battle();
        battle.combatant_mut(HERO).hp = 1;
        of_level_4(&mut battle, HERO, Element::Life);
        let mut events = Vec::new();

        battle.apply_effect(
            HERO,
            WOLF,
            &blow(Element::Life, 8),
            Delivery::default(),
            &mut events,
        );

        let dealt = 300 - battle.combatant(WOLF).unwrap().hp();
        let hero = battle.combatant(HERO).unwrap();
        assert_eq!(hero.hp(), (1 + 4 * dealt).min(300));
    }

    #[test]
    fn gravity_takes_agility_until_the_target_is_out_of_time() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).stats.max_hp = 9999;
        battle.combatant_mut(WOLF).hp = 9999;
        battle.combatant_mut(WOLF).gravity_taken = 1_100;
        of_level_4(&mut battle, HERO, Element::Gravity);
        let mut events = Vec::new();

        // A Gravity 4 striker: a point every 60 damage.
        battle.after_elemental_hit(HERO, WOLF, Element::Gravity, 125, &mut events);

        // 1 100 + 125 × 20 = 3 600: three points.
        assert_eq!(battle.combatant(WOLF).unwrap().stats.attributes.agility, 47);
        battle.combatant_mut(WOLF).stats.attributes.agility = 1;
        battle.after_elemental_hit(HERO, WOLF, Element::Gravity, 60, &mut events);
        let wolf = battle.combatant(WOLF).unwrap();
        assert_eq!(wolf.stats.attributes.agility, 0);
        assert!(wolf.has_status(StatusKind::Timeless));
    }

    #[test]
    fn death_takes_max_mp_and_a_spent_spirit_cannot_be_revived() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).stats.max_mp = 2;
        battle.combatant_mut(WOLF).mp = 2;
        let mut events = Vec::new();
        let death = Element::Death;

        // A level 1 striker: a point every 60 damage.
        battle.after_elemental_hit(HERO, WOLF, death, 60, &mut events);
        assert_eq!(battle.combatant(WOLF).unwrap().stats.max_mp, 1);
        battle.after_elemental_hit(HERO, WOLF, death, 60, &mut events);

        let wolf = battle.combatant(WOLF).unwrap();
        assert!(wolf.is_out());
        assert!(wolf.has_status(StatusKind::Death));
        battle.apply_effect(
            HERO,
            WOLF,
            &Effect::Revive { hp_percent: 50 },
            Delivery::default(),
            &mut events,
        );
        assert!(battle.combatant(WOLF).unwrap().is_out());
    }

    #[test]
    fn a_plasma_blow_tries_as_many_statuses_as_its_strikers_level() {
        let mut battle = battle();
        battle.combatant_mut(HERO).stats.attributes.luck = 255;
        let mut events = Vec::new();

        battle.plasma(
            HERO,
            WOLF,
            crate::element::ElementLevel::try_from(3).unwrap(),
            &mut events,
        );

        let tried = events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    BattleEvent::StatusApplied { .. } | BattleEvent::StatusResisted { .. }
                )
            })
            .count();
        assert_eq!(tried, 3);
    }

    // --- the Mastery Tree's statuses and passives ----------------------------

    fn pack() -> Battle {
        let mut setup = catalog_setup(
            vec![fighter("hero"), fighter("ally")],
            vec![fighter("wolf"), fighter("other-wolf")],
        );
        for member in setup
            .encounter
            .party
            .iter_mut()
            .chain(setup.encounter.enemies.iter_mut())
        {
            // Hardly any criticals: amounts compare exactly.
            member.stats.attributes.luck = 1;
        }
        Battle::new(setup, 9, PartyControl::Player).unwrap()
    }

    const ALLY: CombatantId = CombatantId(1);
    const PACK_WOLF: CombatantId = CombatantId(2);
    const OTHER_WOLF: CombatantId = CombatantId(3);

    #[test]
    fn a_weapon_that_crushes_armor_ignores_part_of_the_defense() {
        let blow = Effect::PhysicalDamage {
            power: 0,
            element: None,
        };
        let damage = |ignore: u8| {
            let mut battle = battle();
            battle.combatant_mut(HERO).stats.equipment.ignore_defense = ignore;
            let mut events = Vec::new();
            battle.apply_effect(HERO, WOLF, &blow, sure(), &mut events);
            300 - battle.combatant(WOLF).unwrap().hp()
        };
        // The fixture's heavy armor stops most of a blow; a mace gets past a
        // share of it.
        assert!(
            damage(30) > damage(0) * 5 / 4,
            "{} vs {}",
            damage(30),
            damage(0)
        );
    }

    #[test]
    fn toxins_raise_the_chance_of_a_status() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).stats.attributes.luck = 0;
        battle.combatant_mut(HERO).stats.equipment.status_chance = 100;
        let mut events = Vec::new();
        for _ in 0..20 {
            battle.inflict(
                HERO,
                WOLF,
                Placement::plain(StatusKind::Silence, Some(10)),
                1,
                &mut events,
            );
        }
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, BattleEvent::StatusResisted { .. }))
        );
    }

    fn sure() -> Delivery {
        Delivery {
            sure_hit: true,
            ..Delivery::default()
        }
    }

    fn strike_once(
        battle: &mut Battle,
        actor: CombatantId,
        target: CombatantId,
    ) -> Vec<BattleEvent> {
        let mut events = Vec::new();
        let effect = Effect::MagicalDamage {
            power: 8,
            element: None,
        };
        battle.apply_effect(actor, target, &effect, sure(), &mut events);
        events
    }

    fn hp_lost(battle: &Battle, id: CombatantId) -> u32 {
        300 - battle.combatant(id).unwrap().hp()
    }

    fn give(battle: &mut Battle, id: CombatantId, placement: Placement) {
        let mut events = Vec::new();
        battle.place_status(id, placement, false, &mut events);
    }

    fn status(kind: StatusKind, potency: u16, by: Option<CombatantId>) -> Placement {
        Placement {
            potency,
            by,
            ..Placement::plain(kind, Some(600))
        }
    }

    #[test]
    fn a_frozen_target_takes_triple_damage_once_and_thaws() {
        let mut battle = pack();
        strike_once(&mut battle, CombatantId(0), PACK_WOLF);
        let plain = hp_lost(&battle, PACK_WOLF);
        battle.combatant_mut(PACK_WOLF).hp = 300;
        give(&mut battle, PACK_WOLF, status(StatusKind::Freeze, 0, None));

        strike_once(&mut battle, CombatantId(0), PACK_WOLF);

        // Damage rolls vary a little from blow to blow.
        let shattered = hp_lost(&battle, PACK_WOLF);
        assert!(
            (plain * 5 / 2..=plain * 7 / 2).contains(&shattered),
            "{shattered} vs {plain}"
        );
        assert!(
            !battle
                .combatant(PACK_WOLF)
                .unwrap()
                .has_status(StatusKind::Freeze)
        );
    }

    #[test]
    fn an_electrified_target_sends_a_strike_at_another_of_its_side() {
        let mut battle = pack();
        give(
            &mut battle,
            PACK_WOLF,
            status(StatusKind::Electrified, 0, Some(CombatantId(0))),
        );

        strike_once(&mut battle, CombatantId(0), PACK_WOLF);

        assert!(
            hp_lost(&battle, OTHER_WOLF) > 0,
            "the arc reached the other wolf"
        );
    }

    #[test]
    fn shadow_bind_shares_the_damage_with_the_other_bound_foe() {
        let mut battle = pack();
        give(
            &mut battle,
            PACK_WOLF,
            status(StatusKind::ShadowBind, 50, None),
        );
        give(
            &mut battle,
            OTHER_WOLF,
            status(StatusKind::ShadowBind, 50, None),
        );

        strike_once(&mut battle, CombatantId(0), PACK_WOLF);

        let dealt = hp_lost(&battle, PACK_WOLF);
        assert_eq!(hp_lost(&battle, OTHER_WOLF), dealt / 2);
    }

    #[test]
    fn a_redeemed_ally_takes_nothing_and_the_paladin_takes_the_blow() {
        let mut battle = pack();
        give(
            &mut battle,
            ALLY,
            status(StatusKind::Redemption, 0, Some(CombatantId(0))),
        );

        strike_once(&mut battle, PACK_WOLF, ALLY);

        assert_eq!(hp_lost(&battle, ALLY), 0);
        assert!(hp_lost(&battle, CombatantId(0)) > 0);
    }

    #[test]
    fn an_aegis_spares_one_killing_blow_for_part_of_max_mp() {
        let mut battle = pack();
        give(&mut battle, ALLY, Placement::plain(StatusKind::Aegis, None));
        battle.combatant_mut(ALLY).hp = 1;
        battle.combatant_mut(ALLY).hp = 5;

        strike_once(&mut battle, PACK_WOLF, ALLY);

        let ally = battle.combatant(ALLY).unwrap();
        assert_eq!(ally.hp(), 1);
        assert_eq!(ally.stats.max_mp, 30, "40% of 50 MP is gone");
        assert!(!ally.has_status(StatusKind::Aegis));
    }

    #[test]
    fn a_reflecting_shield_sends_a_share_back_to_the_attacker() {
        let mut battle = pack();
        give(
            &mut battle,
            ALLY,
            status(StatusKind::ReflectShield, 50, None),
        );

        strike_once(&mut battle, PACK_WOLF, ALLY);

        let taken = hp_lost(&battle, ALLY);
        assert_eq!(hp_lost(&battle, PACK_WOLF), taken / 2);
    }

    #[test]
    fn a_counterattack_answers_a_physical_blow_but_not_a_spell() {
        let mut battle = pack();
        battle.combatant_mut(ALLY).passives = vec![Passive::Counterattack { percent: 100 }];
        strike_once(&mut battle, PACK_WOLF, ALLY);
        assert_eq!(hp_lost(&battle, PACK_WOLF), 0, "spells are not answered");

        let mut events = Vec::new();
        let blow = Effect::PhysicalDamage {
            power: 16,
            element: None,
        };
        battle.apply_effect(PACK_WOLF, ALLY, &blow, sure(), &mut events);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, BattleEvent::Damaged { target, .. } if *target == PACK_WOLF)),
            "the wolf was struck back (or missed): {events:?}"
        );
    }

    #[test]
    fn mana_drain_moves_mp_and_a_sturdy_boss_loses_half() {
        let mut battle = pack();
        battle.combatant_mut(CombatantId(0)).mp = 0;
        let mut events = Vec::new();
        battle.apply_effect(
            CombatantId(0),
            PACK_WOLF,
            &Effect::DrainMp { amount: 20 },
            sure(),
            &mut events,
        );
        assert_eq!(battle.combatant(PACK_WOLF).unwrap().mp(), 30);
        assert_eq!(battle.combatant(CombatantId(0)).unwrap().mp(), 20);

        battle.combatant_mut(OTHER_WOLF).sturdy = true;
        battle.apply_effect(
            CombatantId(0),
            OTHER_WOLF,
            &Effect::DrainMp { amount: 20 },
            sure(),
            &mut events,
        );
        assert_eq!(battle.combatant(OTHER_WOLF).unwrap().mp(), 40);
    }

    #[test]
    fn mana_transfer_gives_mp_to_an_ally() {
        let mut battle = pack();
        battle.combatant_mut(ALLY).mp = 0;
        let mut events = Vec::new();
        battle.apply_effect(
            CombatantId(0),
            ALLY,
            &Effect::GiveMp { amount: 30 },
            sure(),
            &mut events,
        );
        assert_eq!(battle.combatant(ALLY).unwrap().mp(), 30);
    }

    #[test]
    fn dispel_takes_buffs_off_and_leaves_ailments() {
        let mut battle = pack();
        give(&mut battle, PACK_WOLF, status(StatusKind::Haste, 0, None));
        give(&mut battle, PACK_WOLF, status(StatusKind::Poison, 0, None));
        let mut events = Vec::new();
        let dispel = Effect::Dispel {
            count: 2,
            accuracy: 255,
        };
        battle.combatant_mut(PACK_WOLF).stats.attributes.luck = 0;
        battle.apply_effect(CombatantId(0), PACK_WOLF, &dispel, sure(), &mut events);

        let wolf = battle.combatant(PACK_WOLF).unwrap();
        assert!(!wolf.has_status(StatusKind::Haste));
        assert!(wolf.has_status(StatusKind::Poison));
    }
}
