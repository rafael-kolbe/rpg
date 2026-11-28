//! Applying an action's [`Effect`] to one target.
//!
//! Random rolls happen here; the arithmetic is in [`crate::damage`]. The order
//! of damage modifiers follows `PLAN.md` §3: element and critical are part of
//! the damage, Guard and the barriers halve it, Distracted multiplies the
//! result last, then the 9999 cap applies.

use crate::action::{ActionDef, Affinity, Boosted, Effect};
use crate::battle::Battle;
use crate::damage::{
    self, CRITICAL_BP, DEATH_UNIT, DISTRACTED_BP, ECHO_BP, FULL_BP, GRAVITY_UNIT, HALF_BP,
    MAX_DAMAGE, after_defense, critical_chance, drain_weight, guard_chance, heal, hit_chance,
    life_drain, magical_base, physical_base, plasma_status_chance, status_chance, with_variance,
};
use crate::element::{self, Element, Ratio};
use crate::event::{BattleEvent, CancelReason, StatusEndReason};
use crate::ids::CombatantId;
use crate::setup::MAX_PER_SIDE;
use crate::stats::{Attributes, from_item};
use crate::status::{ActiveStatus, GUARD_PERCENT, StatusKind};
use utils::numbers::saturating_u32;

/// How an action carries its effect to a target: up close or from afar,
/// and how much stronger or weaker than written (a secondary attribute, an
/// echo). Each share is in basis points of what the effect says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Delivery {
    /// A close-range blow: Strength drives its damage, Dexterity otherwise.
    pub(crate) melee: bool,
    /// Damage or healing.
    pub(crate) amount_bp: u64,
    /// The chance of a status.
    pub(crate) chance_bp: u64,
    /// How long a status lasts.
    pub(crate) duration_bp: u64,
}

impl Default for Delivery {
    fn default() -> Self {
        Self {
            melee: true,
            amount_bp: FULL_BP,
            chance_bp: FULL_BP,
            duration_bp: FULL_BP,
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

/// Extra magical damage under Focus, in percent.
const FOCUS_BONUS_PERCENT: u64 = 30;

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
            Effect::RestoreHp { amount } => {
                let vitality = self.combatants[usize::from(target.0)]
                    .stats
                    .attributes
                    .vitality;
                let amount = from_item(u64::from(*amount), vitality).min(MAX_DAMAGE);
                self.restore_hp(target, amount, events);
            }
            Effect::RestoreMp { amount } => self.restore_mp(target, *amount, events),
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
            Effect::ApplyStatus {
                status,
                duration_ticks,
                accuracy,
            } => {
                let (duration, accuracy) = delivered(*duration_ticks, *accuracy, delivery);
                self.inflict(actor, target, *status, duration, accuracy, events);
            }
            Effect::Identify => self.apply_status(target, StatusKind::Analyzed, None, events),
            Effect::RemoveStatus { statuses } => {
                for &status in statuses {
                    if self.combatant_mut(target).remove_status(status) {
                        events.push(BattleEvent::StatusRemoved {
                            target,
                            status,
                            reason: StatusEndReason::Cured,
                        });
                    }
                }
            }
            Effect::Devour => {
                let hp = self.combatants[usize::from(target.0)].hp;
                self.combatant_mut(target).devoured = true;
                self.knock_out(target, events);
                self.restore_hp(actor, u64::from(hp), events);
            }
            Effect::Steal => self.steal(actor, target, events),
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
        let chance = critical_chance(
            stats.attributes.luck,
            stats.level,
            aimed_at.stats.level,
            stats.equipment.critical_chance,
        ) / 2;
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
    fn steal(&mut self, actor: CombatantId, target: CombatantId, events: &mut Vec<BattleEvent>) {
        let thief = &self.combatants[usize::from(actor.0)];
        let victim = &self.combatants[usize::from(target.0)];
        let chance = damage::steal_chance(
            thief.stats.attributes.dexterity,
            thief.stats.level,
            victim.stats.attributes.agility,
            victim.stats.level,
        );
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

    /// MP an item restores: more with the target's Spirit.
    fn restore_mp(&mut self, target: CombatantId, amount: u16, events: &mut Vec<BattleEvent>) {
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
        let Blow {
            kind,
            power,
            element,
        } = blow;
        let attacker = self.combatants[usize::from(actor.0)].stats;
        let defender = &self.combatants[usize::from(target.0)];
        let defender_level = defender.stats.level;

        let (raw, barrier) = match kind {
            DamageKind::Physical => (
                after_defense(
                    power,
                    defender.stats.defense(),
                    physical_base(attacker.attack(delivery.melee), attacker.level),
                ),
                defender.has_status(StatusKind::Barrier),
            ),
            DamageKind::Magical => (
                after_defense(
                    power,
                    defender.stats.magic_defense(),
                    magical_base(attacker.magic_attack(), attacker.level),
                ),
                defender.has_status(StatusKind::MagicBarrier),
            ),
        };
        let guard = defender
            .can_guard()
            .then(|| guard_chance(GUARD_PERCENT, defender.stats.attributes.luck));
        let elemental = elemental_part(element, defender.element);
        let mut modifiers = Modifiers {
            elemental: elemental.unwrap_or_default(),
            critical_bp: None,
            guarded: false,
            barrier,
            distracted: defender.has_status(StatusKind::Distracted),
        };

        if matches!(kind, DamageKind::Physical) {
            // Turned away or asleep: no chance to evade.
            let can_evade = !modifiers.distracted && !defender.has_status(StatusKind::Sleep);
            let chance = hit_chance(
                attacker.equipment.weapon_accuracy,
                attacker.attributes.dexterity,
                defender.stats.attributes.agility,
                defender.stats.equipment.evasion,
            );
            if can_evade && !self.rng.chance_percent(chance) {
                events.push(BattleEvent::Missed { target });
                return;
            }
        }

        let user = &self.combatants[usize::from(actor.0)];
        let mut bonus = 100
            + element.map_or(0, |e| {
                u64::from(user.element_boost.get(&e).copied().unwrap_or(0))
            });
        if matches!(kind, DamageKind::Magical) && user.has_status(StatusKind::Focus) {
            bonus += FOCUS_BONUS_PERCENT;
        }
        let raw = damage::scale(raw * bonus / 100, delivery.amount_bp);
        let raw = with_variance(raw, self.rng.below(256));
        // The same element: the target drinks it in.
        if let Err(share) = elemental {
            self.restore_hp(target, share.of(raw).clamp(1, MAX_DAMAGE), events);
            return;
        }
        if matches!(kind, DamageKind::Physical) {
            let chance = critical_chance(
                attacker.attributes.luck,
                attacker.level,
                defender_level,
                attacker.equipment.critical_chance,
            );
            if self.rng.chance_percent(chance) {
                modifiers.critical_bp = Some(
                    CRITICAL_BP
                        + u64::from(attacker.equipment.critical_damage)
                        + damage::strength_bp(attacker.attributes.strength),
                );
            }
            modifiers.guarded = guard.is_some_and(|chance| self.rng.chance_percent(chance));
        }

        let amount = finish(raw, modifiers);
        let dealt = self.take_damage(
            target,
            amount,
            modifiers.critical_bp.is_some(),
            modifiers,
            events,
        );
        if let Some(element) = element
            && dealt > 0
        {
            self.after_elemental_hit(actor, target, element, dealt, events);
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
        });
        if amount == 0 {
            return 0;
        }

        for status in [StatusKind::Distracted, StatusKind::Sleep] {
            if combatant.remove_status(status) {
                events.push(BattleEvent::StatusRemoved {
                    target,
                    status,
                    reason: StatusEndReason::Hit,
                });
            }
        }

        if combatant.hp == 0 {
            self.knock_out(target, events);
        } else {
            self.offer_escape(target, events);
        }
        lost
    }

    fn restore_hp(&mut self, target: CombatantId, amount: u64, events: &mut Vec<BattleEvent>) {
        let combatant = self.combatant_mut(target);
        let missing = combatant.stats.max_hp - combatant.hp;
        let restored = saturating_u32(amount).min(missing);
        combatant.hp += restored;
        events.push(BattleEvent::Healed {
            target,
            amount: restored,
        });
    }

    /// A status from an action: immunity first, then, against an opponent,
    /// the accuracy roll resisted by Luck. Allies always receive it.
    fn inflict(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        status: StatusKind,
        duration_ticks: Option<u16>,
        accuracy: u8,
        events: &mut Vec<BattleEvent>,
    ) {
        let defender = &self.combatants[usize::from(target.0)];
        let hostile = defender.side != self.combatants[usize::from(actor.0)].side;
        let immune = defender.status_immunities.contains(&status);
        if hostile && !immune {
            let chance = status_chance(accuracy, defender.stats.attributes.luck);
            if !self.rng.chance_percent(chance) {
                events.push(BattleEvent::StatusResisted { target, status });
                return;
            }
        }
        self.apply_status(target, status, duration_ticks, events);
    }

    pub(crate) fn apply_status(
        &mut self,
        target: CombatantId,
        status: StatusKind,
        duration_ticks: Option<u16>,
        events: &mut Vec<BattleEvent>,
    ) {
        let combatant = self.combatant_mut(target);
        if combatant.status_immunities.contains(&status) {
            events.push(BattleEvent::StatusImmune { target, status });
            return;
        }

        let opposite = match status {
            StatusKind::Haste => Some(StatusKind::Slow),
            StatusKind::Slow => Some(StatusKind::Haste),
            _ => None,
        };
        if let Some(opposite) = opposite
            && combatant.remove_status(opposite)
        {
            events.push(BattleEvent::StatusRemoved {
                target,
                status: opposite,
                reason: StatusEndReason::Replaced,
            });
        }

        // Re-applying refreshes the timer instead of stacking.
        combatant.remove_status(status);
        combatant
            .statuses
            .push(ActiveStatus::new(status, duration_ticks));
        events.push(BattleEvent::StatusApplied { target, status });

        if status == StatusKind::Sleep {
            combatant.reset_turn();
            self.cancel_queued(target, CancelReason::ActorAsleep, events);
        }
        // Paralysis empties a charging gauge; an action already waiting runs
        // (and may fail).
        let combatant = self.combatant_mut(target);
        if status == StatusKind::Paralyze
            && combatant.state == crate::combatant::TurnState::Charging
        {
            combatant.atb = 0;
        }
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
            .push(ActiveStatus::new(StatusKind::Distracted, None));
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
            battle.inflict(hero, wolf, StatusKind::Silence, Some(10), 10, &mut events);
        }
        battle.inflict(hero, hero, StatusKind::Haste, Some(100), 1, &mut events);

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
}
