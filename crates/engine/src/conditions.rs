//! Statuses coming and going: the chance of a hostile one, immunities (and
//! what Disease, a boss's firmness and an Unbreakable Oath do to them), what
//! a status does the moment it lands or ends (Stun empties the gauge, a
//! Blessing raises attributes), and the pulses of time (Poison, Regen,
//! Bleeding, Burn, the MP an Aegis or an Arcane Barrier drains).

use crate::battle::Battle;
use crate::damage::status_chance;
use crate::element::Element;
use crate::event::{BattleEvent, CancelReason, StatusEndReason};
use crate::ids::CombatantId;
use crate::status::{
    ActiveStatus, BURN_BASE, POISON_BASE, POISON_INTERVAL_TICKS, PULSE_INTERVAL_TICKS,
    PULSE_PERCENT, Passive, StatusKind,
};
use utils::numbers::saturating_u32;

/// Ticks a sturdy boss shrugs off a status after it ended (30 s).
pub(crate) const STURDY_TICKS: u32 = 300;
/// Ticks between two MP drains of an Aegis or an Arcane Barrier (5 s).
const DRAIN_INTERVAL_TICKS: u16 = 50;
/// Most Break stacks.
pub(crate) const MAX_BREAK_STACKS: u8 = 5;
/// Most Frenzy stacks.
pub(crate) const MAX_FRENZY_STACKS: u8 = 10;
/// Defense a Break stack takes, percent.
pub(crate) const BREAK_PERCENT: u16 = 6;
/// Share of a status's time a Diseased target immune to it still suffers,
/// before a Plague Dart's +effect, percent.
const DISEASE_SHARE: u16 = 25;

/// A status about to be placed, with what it carries.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placement {
    pub(crate) status: StatusKind,
    pub(crate) duration_ticks: Option<u16>,
    pub(crate) potency: u16,
    pub(crate) by: Option<CombatantId>,
    pub(crate) element: Option<Element>,
}

impl Placement {
    pub(crate) fn plain(status: StatusKind, duration_ticks: Option<u16>) -> Self {
        Self {
            status,
            duration_ticks,
            potency: 0,
            by: None,
            element: None,
        }
    }
}

/// Most charges a Sacred Veil holds.
pub(crate) const MAX_VEIL_CHARGES: u16 = 4;

/// Most charges an Impetus holds (each one hasted gauge fill).
pub(crate) const MAX_IMPETUS_CHARGES: u16 = 4;

/// Statuses whose end makes a sturdy boss shrug them off for a while: the
/// ones an action brings, not the battle's own (Distracted, Death…).
fn firmness_counts(status: StatusKind) -> bool {
    status.is_harmful()
        && !matches!(
            status,
            StatusKind::Distracted | StatusKind::Timeless | StatusKind::Death | StatusKind::Break
        )
}

impl Battle {
    /// A status from an action. Against an opponent: an Unbreakable Oath
    /// stops it, then the chance (with the user's and the target's
    /// passives) resisted by Luck, which a Disease cancels. An immunity holds,
    /// except under Disease, which lets the status through for a share of
    /// its time. Allies always receive it.
    pub(crate) fn inflict(
        &mut self,
        actor: CombatantId,
        target: CombatantId,
        placement: Placement,
        accuracy: u8,
        events: &mut Vec<BattleEvent>,
    ) {
        let status = placement.status;
        let user = &self.combatants[usize::from(actor.0)];
        let defender = &self.combatants[usize::from(target.0)];
        let hostile = defender.side != user.side;
        let mut placement = Placement {
            by: Some(actor),
            ..placement
        };
        if !hostile {
            self.place_status(target, placement, false, events);
            return;
        }
        if defender.has_status(StatusKind::UnbreakableOath) {
            events.push(BattleEvent::StatusImmune { target, status });
            return;
        }
        if defender.has_status(StatusKind::SacredVeil) {
            self.spend_veil_charge(target, events);
            events.push(BattleEvent::StatusImmune { target, status });
            return;
        }
        let diseased = defender.has_status(StatusKind::Disease);
        let immune = defender.status_immunities.contains(&status);
        let by_rank = defender.rank.status_immunities().contains(&status);
        if immune && (by_rank || !(diseased && status != StatusKind::Disease)) {
            events.push(BattleEvent::StatusImmune { target, status });
            return;
        }
        if immune {
            let share = DISEASE_SHARE + defender.potency(StatusKind::Disease);
            placement.duration_ticks = placement.duration_ticks.map(|ticks| {
                u16::try_from(u32::from(ticks) * u32::from(share) / 100).unwrap_or(ticks)
            });
        }
        let more = user.passive_sum(|p| match p {
            Passive::StatusChance { percent } => Some(*percent),
            _ => None,
        }) + u16::from(user.stats.equipment.status_chance);
        let less = defender.passive_sum(|p| match p {
            Passive::StatusResist { percent } => Some(*percent),
            _ => None,
        }) + defender.potency(StatusKind::Steadfast);
        let accuracy = u8::try_from((u16::from(accuracy) + more).saturating_sub(less).min(255))
            .unwrap_or(u8::MAX);
        let luck = if diseased {
            0
        } else {
            defender.stats.attributes.luck
        };
        if !self.rng.chance_percent(status_chance(accuracy, luck)) {
            events.push(BattleEvent::StatusResisted { target, status });
            return;
        }
        self.place_status(target, placement, immune, events);
    }

    /// A Sacred Veil stopped a status: one charge fewer, and the veil ends
    /// with the last.
    fn spend_veil_charge(&mut self, target: CombatantId, events: &mut Vec<BattleEvent>) {
        let left = self
            .combatant_mut(target)
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::SacredVeil)
            .map_or(0, |veil| {
                veil.potency = veil.potency.saturating_sub(1);
                veil.potency
            });
        if left == 0 {
            self.end_status(target, StatusKind::SacredVeil, StatusEndReason::Hit, events);
        }
    }

    /// A gauge filled on an Impetus charge: the charge is spent, and the
    /// Impetus ends with the last.
    pub(crate) fn spend_impetus_charge(&mut self, id: CombatantId, events: &mut Vec<BattleEvent>) {
        let Some(impetus) = self
            .combatant_mut(id)
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::Impetus && s.counting)
        else {
            return;
        };
        impetus.counting = false;
        impetus.potency = impetus.potency.saturating_sub(1);
        if impetus.potency == 0 {
            self.end_status(id, StatusKind::Impetus, StatusEndReason::Spent, events);
        }
    }

    /// Places a status no roll stands in the way of (a knockout's, an
    /// identification, a monster's own buff).
    pub(crate) fn apply_status(
        &mut self,
        target: CombatantId,
        status: StatusKind,
        duration_ticks: Option<u16>,
        events: &mut Vec<BattleEvent>,
    ) {
        self.place_status(
            target,
            Placement::plain(status, duration_ticks),
            false,
            events,
        );
    }

    /// Puts a status on `target`: what it does the moment it lands, and the
    /// event. A re-applied status refreshes instead of stacking, except
    /// Break and Frenzy, which pile up. `past_immunity` places it although the target
    /// is immune (Disease).
    pub(crate) fn place_status(
        &mut self,
        target: CombatantId,
        placement: Placement,
        past_immunity: bool,
        events: &mut Vec<BattleEvent>,
    ) {
        let status = placement.status;
        let tick = self.tick;
        let combatant = &self.combatants[usize::from(target.0)];
        let immune = combatant.status_immunities.contains(&status) && !past_immunity;
        let firm = combatant
            .sturdy_until
            .get(&status)
            .is_some_and(|&until| tick < until);
        let most = match status {
            StatusKind::Break => MAX_BREAK_STACKS,
            StatusKind::Frenzy => MAX_FRENZY_STACKS,
            _ => 1,
        };
        let stacks = combatant
            .status(status)
            .map_or(1, |s| (s.stacks + 1).min(most));
        if immune || firm {
            events.push(BattleEvent::StatusImmune { target, status });
            return;
        }

        let opposite = match status {
            StatusKind::Haste => Some(StatusKind::Slow),
            StatusKind::Slow => Some(StatusKind::Haste),
            _ => None,
        };
        if let Some(opposite) = opposite {
            self.end_status(target, opposite, StatusEndReason::Replaced, events);
        }

        // Re-applying refreshes: what the old one gave is taken back first.
        let mut was_counting = false;
        if let Some(old) = self.take_status(target, status) {
            self.unapply(target, &old);
            was_counting = old.counting;
        }
        let potency = match status {
            // A poison's pulse grows with the level and the Magic of whoever
            // gave it.
            StatusKind::Poison => {
                placement
                    .potency
                    .saturating_add(placement.by.map_or(POISON_BASE, |by| {
                        poison_pulse(&self.combatants[usize::from(by.0)].stats)
                    }))
            }
            // A bleeding's pulse: the same, by the body of whoever cut.
            StatusKind::Bleeding => {
                placement
                    .potency
                    .saturating_add(placement.by.map_or(POISON_BASE, |by| {
                        bleed_pulse(&self.combatants[usize::from(by.0)].stats)
                    }))
            }
            StatusKind::Burn => self.burn_pulse(&placement),
            StatusKind::SacredVeil => placement.potency.clamp(1, MAX_VEIL_CHARGES),
            StatusKind::Impetus => placement.potency.clamp(1, MAX_IMPETUS_CHARGES),
            _ => placement.potency,
        };
        let mut active = ActiveStatus::new(status, placement.duration_ticks);
        active.potency = potency;
        active.stacks = stacks;
        active.by = placement.by;
        active.element = placement.element;
        if matches!(status, StatusKind::Aegis | StatusKind::ArcaneBarrier) {
            // Their potency is the MP they drain.
            active.drain = potency;
        }
        if status == StatusKind::Impetus {
            // A gauge already empty (the caster's own, just spent) starts
            // its hasted fill now; any other waits for its next one.
            let bearer = self.combatant(target);
            active.counting = was_counting
                || bearer.is_some_and(|c| {
                    c.atb == 0 && c.state == crate::combatant::TurnState::Charging
                });
        }
        self.apply_boosts(target, &mut active);
        self.combatant_mut(target).statuses.push(active);
        events.push(BattleEvent::StatusApplied { target, status });

        let combatant = self.combatant_mut(target);
        match status {
            StatusKind::Sleep | StatusKind::Stun => {
                combatant.reset_turn();
                self.cancel_queued(target, CancelReason::ActorAsleep, events);
            }
            // Paralysis empties a charging gauge; an action already waiting
            // runs (and may fail).
            StatusKind::Paralyze if combatant.state == crate::combatant::TurnState::Charging => {
                combatant.atb = 0;
            }
            _ => {}
        }
    }

    /// A burn's damage: it grows with the level and the Magic of whoever
    /// lit it, at its action's strength (100 = all of it), and with its
    /// Combustion and its Fire boosts.
    fn burn_pulse(&self, placement: &Placement) -> u16 {
        let strength = if placement.potency == 0 {
            100
        } else {
            u32::from(placement.potency)
        };
        let pulse = placement.by.map_or(BURN_BASE * strength / 100, |by| {
            let caster = &self.combatants[usize::from(by.0)];
            let combustion = caster.passive_sum(|p| match p {
                Passive::StatusBoost {
                    status: StatusKind::Burn,
                    percent,
                } => Some(*percent),
                _ => None,
            });
            let fire_boost = caster
                .element_boost
                .get(&Element::Fire)
                .copied()
                .unwrap_or(0);
            let boost = u32::from(combustion) + u32::from(fire_boost);
            let base = BURN_BASE
                + 2 * u32::from(caster.stats.level)
                + 3 * u32::from(caster.stats.attributes.magic);
            base * strength / 100 * (100 + boost) / 100
        });
        u16::try_from(pulse).unwrap_or(u16::MAX)
    }

    /// Removes `kind` from `target`, takes back what it gave, reports it, and
    /// makes a sturdy boss shrug it off for a while. Whether it was there.
    pub(crate) fn end_status(
        &mut self,
        target: CombatantId,
        kind: StatusKind,
        reason: StatusEndReason,
        events: &mut Vec<BattleEvent>,
    ) -> bool {
        let Some(old) = self.take_status(target, kind) else {
            return false;
        };
        self.unapply(target, &old);
        events.push(BattleEvent::StatusRemoved {
            target,
            status: kind,
            reason,
        });
        self.firm_against(target, kind);
        true
    }

    /// A sturdy foe (a miniboss or a boss) shrugs off `kind` for a while
    /// after it ended.
    fn firm_against(&mut self, target: CombatantId, kind: StatusKind) {
        let until = self.tick + STURDY_TICKS;
        let combatant = self.combatant_mut(target);
        if combatant.rank.is_sturdy() && firmness_counts(kind) {
            combatant.sturdy_until.insert(kind, until);
        }
    }

    fn take_status(&mut self, target: CombatantId, kind: StatusKind) -> Option<ActiveStatus> {
        let combatant = self.combatant_mut(target);
        let index = combatant.statuses.iter().position(|s| s.kind == kind)?;
        Some(combatant.statuses.remove(index))
    }

    /// What a status gives the moment it lands: a Blessing's Vitality and
    /// Spirit (with the max HP and MP they bring), a Mind Elevation's
    /// Magic. The current HP and MP do not move.
    fn apply_boosts(&mut self, target: CombatantId, active: &mut ActiveStatus) {
        let combatant = self.combatant_mut(target);
        let stats = &mut combatant.stats;
        let points = active.potency;
        match active.kind {
            StatusKind::Blessing => {
                let vitality = stats.attributes.vitality;
                let spirit = stats.attributes.spirit;
                let hp = raise(stats.max_hp, vitality, points);
                let mp = raise(u32::from(stats.max_mp), spirit, points);
                active.hp_boost = hp - stats.max_hp;
                active.mp_boost = u16::try_from(mp - u32::from(stats.max_mp)).unwrap_or(0);
                stats.max_hp += active.hp_boost;
                stats.max_mp = stats.max_mp.saturating_add(active.mp_boost);
                stats.attributes.vitality = vitality.saturating_add(points);
                stats.attributes.spirit = spirit.saturating_add(points);
            }
            StatusKind::MindElevation => {
                stats.attributes.magic = stats.attributes.magic.saturating_add(points);
            }
            _ => {}
        }
    }

    /// Takes back what [`Battle::apply_boosts`] gave.
    pub(crate) fn unapply(&mut self, target: CombatantId, old: &ActiveStatus) {
        let combatant = self.combatant_mut(target);
        let stats = &mut combatant.stats;
        match old.kind {
            StatusKind::Blessing => {
                stats.attributes.vitality = stats.attributes.vitality.saturating_sub(old.potency);
                stats.attributes.spirit = stats.attributes.spirit.saturating_sub(old.potency);
                stats.max_hp = stats.max_hp.saturating_sub(old.hp_boost).max(1);
                stats.max_mp = stats.max_mp.saturating_sub(old.mp_boost).max(1);
                combatant.hp = combatant.hp.min(combatant.stats.max_hp);
                combatant.mp = combatant.mp.min(combatant.stats.max_mp);
            }
            StatusKind::MindElevation => {
                stats.attributes.magic = stats.attributes.magic.saturating_sub(old.potency);
            }
            _ => {}
        }
    }

    /// A Disease passes on when its bearer falls: to the nearest standing
    /// ally of it without one, for half the time that was left.
    pub(crate) fn pass_disease(&mut self, fallen: CombatantId, events: &mut Vec<BattleEvent>) {
        let combatant = &self.combatants[usize::from(fallen.0)];
        let Some(disease) = combatant.status(StatusKind::Disease).copied() else {
            return;
        };
        let side = combatant.side;
        let left = disease.timer.map_or(0, |t| t.remaining_ticks) / 2;
        let next = self
            .combatants
            .iter()
            .filter(|c| c.side == side && c.id != fallen && !c.is_out())
            .filter(|c| !c.has_status(StatusKind::Disease))
            .min_by_key(|c| (c.id.0.abs_diff(fallen.0), c.id.0))
            .map(|c| c.id);
        if let Some(next) = next
            && left > 0
        {
            let placement = Placement {
                potency: disease.potency,
                by: disease.by,
                ..Placement::plain(StatusKind::Disease, Some(left))
            };
            self.place_status(next, placement, false, events);
        }
    }

    /// One tick of every status: timers run down (and what ends is taken
    /// back), pulses hurt or heal, drains take MP (and end what they can no
    /// longer feed).
    pub(crate) fn tick_statuses(&mut self, events: &mut Vec<BattleEvent>) {
        for index in 0..self.combatants.len() {
            let combatant = &mut self.combatants[index];
            if combatant.is_out() {
                continue;
            }
            let id = combatant.id;
            let mut pulses = Vec::new();
            let mut drains = 0u16;
            let mut expired = Vec::new();
            for status in &mut combatant.statuses {
                let drains_mp = status.drain > 0;
                if pulses_now(status.kind) || drains_mp {
                    status.pulse_ticks += 1;
                    let every = if drains_mp {
                        DRAIN_INTERVAL_TICKS
                    } else if matches!(status.kind, StatusKind::Poison | StatusKind::Bleeding) {
                        POISON_INTERVAL_TICKS
                    } else {
                        PULSE_INTERVAL_TICKS
                    };
                    if status.pulse_ticks >= every {
                        status.pulse_ticks = 0;
                        if drains_mp {
                            drains += status.drain;
                        } else {
                            pulses.push((status.kind, status.potency));
                        }
                    }
                }
                if let Some(timer) = &mut status.timer {
                    timer.remaining_ticks = timer.remaining_ticks.saturating_sub(1);
                    if timer.remaining_ticks == 0 {
                        expired.push(status.kind);
                    }
                }
            }
            for status in expired {
                self.end_status(id, status, StatusEndReason::Expired, events);
            }
            if drains > 0 {
                self.drain_upkeep(id, drains, events);
            }
            for (kind, potency) in pulses {
                self.pulse(id, kind, potency, events);
            }
        }
    }

    /// The MP an Aegis or an Arcane Barrier costs to keep: without enough,
    /// they fade.
    fn drain_upkeep(&mut self, id: CombatantId, cost: u16, events: &mut Vec<BattleEvent>) {
        let combatant = self.combatant_mut(id);
        if combatant.mp >= cost {
            combatant.mp -= cost;
            return;
        }
        combatant.mp = 0;
        for kind in [StatusKind::Aegis, StatusKind::ArcaneBarrier] {
            self.end_status(id, kind, StatusEndReason::Expired, events);
        }
    }

    /// One pulse: Poison and Bleeding take what they carry (no element, no
    /// defense), Burn strikes with Fire what it carries,
    /// Regen gives HP, Serenity MP.
    fn pulse(
        &mut self,
        id: CombatantId,
        kind: StatusKind,
        potency: u16,
        events: &mut Vec<BattleEvent>,
    ) {
        let combatant = self.combatant_mut(id);
        if combatant.is_knocked_out() {
            return;
        }
        let max = combatant.stats.max_hp;
        let fifth = (max * u32::from(PULSE_PERCENT) / 100).max(1);
        let pulse_damage = match kind {
            StatusKind::Poison | StatusKind::Bleeding => u32::from(potency).max(1),
            StatusKind::Burn => {
                self.burn(id, potency, events);
                return;
            }
            StatusKind::Serenity => {
                let max_mp = u32::from(combatant.stats.max_mp);
                let amount = u16::try_from((max_mp * u32::from(potency) / 100).max(1))
                    .unwrap_or(u16::MAX)
                    .min(combatant.stats.max_mp - combatant.mp);
                combatant.mp += amount;
                events.push(BattleEvent::MpRestored { target: id, amount });
                return;
            }
            _ => {
                let restored = saturating_u32(u64::from(fifth)).min(max - combatant.hp);
                combatant.hp += restored;
                events.push(BattleEvent::Regenerated {
                    target: id,
                    amount: restored,
                });
                return;
            }
        };
        let lost = pulse_damage.min(combatant.hp);
        combatant.hp -= lost;
        events.push(BattleEvent::PoisonDamaged {
            target: id,
            amount: lost,
        });
        if combatant.hp == 0 {
            self.knock_out(id, events);
        }
    }
}

/// What a Poison takes each pulse when `poisoner` gives it:
/// `5 + Level / 2 + 3 × Magic`: little each time, for long. Magic weighs
/// the same as in a Burn, so a point of it pays alike in either build.
pub(crate) fn poison_pulse(poisoner: &crate::stats::Stats) -> u16 {
    POISON_BASE
        .saturating_add(u16::from(poisoner.level / 2))
        .saturating_add(poisoner.attributes.magic.saturating_mul(3))
}

/// What a Bleeding takes each pulse when `cutter` gives it: Poison's
/// pulse ([`poison_pulse`]) with the mean of Strength and Dexterity in
/// place of Magic, so a blade cuts as deep as a spell poisons.
pub(crate) fn bleed_pulse(cutter: &crate::stats::Stats) -> u16 {
    let body =
        (u32::from(cutter.attributes.strength) + u32::from(cutter.attributes.dexterity)) * 3 / 2;
    POISON_BASE
        .saturating_add(u16::from(cutter.level / 2))
        .saturating_add(u16::try_from(body).unwrap_or(u16::MAX))
}

/// Whether a status hurts or heals on its own every few seconds.
fn pulses_now(kind: StatusKind) -> bool {
    matches!(
        kind,
        StatusKind::Poison
            | StatusKind::Regen
            | StatusKind::Serenity
            | StatusKind::Bleeding
            | StatusKind::Burn
    )
}

/// Max HP (or MP) once `points` more Vitality (or Spirit) raise it: the
/// same 1.5% every 4 points that built it.
fn raise(max: u32, before: u16, points: u16) -> u32 {
    let old = 800 + 3 * u64::from(before);
    let new = 800 + 3 * (u64::from(before) + u64::from(points));
    saturating_u32(u64::from(max) * new / old)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PartyControl;
    use crate::test_support::{catalog_setup, fighter};

    const HERO: CombatantId = CombatantId(0);
    const WOLF: CombatantId = CombatantId(1);
    const OTHER_WOLF: CombatantId = CombatantId(2);

    fn battle() -> Battle {
        let setup = catalog_setup(
            vec![fighter("hero")],
            vec![fighter("wolf"), fighter("other-wolf")],
        );
        Battle::new(setup, 9, PartyControl::Player).unwrap()
    }

    fn sure(status: StatusKind, ticks: u16) -> Placement {
        Placement::plain(status, Some(ticks))
    }

    #[test]
    fn break_piles_up_to_five_stacks_and_lowers_defense() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).stats.attributes.vitality = 100;
        let before = battle.defense_of(WOLF, true, 0);
        let mut events = Vec::new();
        for _ in 0..7 {
            battle.place_status(
                WOLF,
                Placement::plain(StatusKind::Break, None),
                false,
                &mut events,
            );
        }

        let stacks = battle
            .combatant(WOLF)
            .unwrap()
            .status(StatusKind::Break)
            .unwrap()
            .stacks;
        assert_eq!(stacks, MAX_BREAK_STACKS);
        let after = battle.defense_of(WOLF, true, 0);
        assert!(after < before, "{after} vs {before}");
    }

    #[test]
    fn a_sturdy_boss_shrugs_off_a_status_for_a_while_after_it_ends() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).rank = crate::setup::MonsterRank::Boss;
        let mut events = Vec::new();
        battle.place_status(WOLF, sure(StatusKind::Slow, 100), false, &mut events);
        battle.end_status(WOLF, StatusKind::Slow, StatusEndReason::Cured, &mut events);

        events.clear();
        battle.place_status(WOLF, sure(StatusKind::Slow, 100), false, &mut events);
        assert!(matches!(events[..], [BattleEvent::StatusImmune { .. }]));

        battle.tick += STURDY_TICKS;
        battle.place_status(WOLF, sure(StatusKind::Slow, 100), false, &mut events);
        assert!(battle.combatant(WOLF).unwrap().has_status(StatusKind::Slow));
    }

    #[test]
    fn bleeding_takes_poison_s_pulse_by_the_cutter_s_strength_and_dexterity() {
        let mut battle = battle();
        battle.combatant_mut(HERO).stats.level = 10;
        battle.combatant_mut(HERO).stats.attributes.strength = 20;
        battle.combatant_mut(HERO).stats.attributes.dexterity = 10;
        battle.combatant_mut(HERO).stats.attributes.magic = 0;
        let mut events = Vec::new();
        battle.place_status(
            WOLF,
            Placement {
                by: Some(HERO),
                ..sure(StatusKind::Bleeding, 100)
            },
            false,
            &mut events,
        );
        let hp = battle.combatant(WOLF).unwrap().hp();
        for _ in 0..POISON_INTERVAL_TICKS {
            battle.tick_statuses(&mut events);
        }
        // 5 + 10 / 2 + 3 × (20 + 10) / 2
        assert_eq!(hp - battle.combatant(WOLF).unwrap().hp(), 55);
    }

    #[test]
    fn a_burn_takes_200_twice_the_level_and_three_times_the_magic_at_its_strength() {
        let burn = |battle: &mut Battle, strength: u16| {
            let mut events = Vec::new();
            let placement = Placement {
                potency: strength,
                by: Some(HERO),
                ..sure(StatusKind::Burn, 300)
            };
            battle.place_status(WOLF, placement, false, &mut events);
            battle.combatant(WOLF).unwrap().potency(StatusKind::Burn)
        };

        // The fixture: level 10, Magic 20.
        assert_eq!(burn(&mut battle(), 100), 200 + 2 * 10 + 3 * 20);
        assert_eq!(burn(&mut battle(), 150), 420);

        // Fire boosts (Fire Mastery, gear) raise it too.
        let mut boosted = battle();
        boosted
            .combatant_mut(HERO)
            .element_boost
            .insert(Element::Fire, 25);
        assert_eq!(burn(&mut boosted, 100), 350);
    }

    #[test]
    fn a_burn_strikes_with_fire_through_magic_defense_the_elemental_table_and_a_barrier() {
        let pulse = |battle: &mut Battle| {
            let mut events = Vec::new();
            let before = battle.combatant(WOLF).unwrap().hp;
            battle.burn(WOLF, 200, &mut events);
            (before - battle.combatant(WOLF).unwrap().hp, events)
        };

        let mut plain = battle();
        let magic_defense = plain.defense_of(WOLF, false, 0);
        let softened = u32::try_from(crate::damage::soften(200, magic_defense)).unwrap();
        assert!(softened < 200);
        assert_eq!(pulse(&mut plain).0, softened);

        let mut tough = battle();
        tough.combatant_mut(WOLF).stats.attributes.spirit += 100;
        assert!(pulse(&mut tough).0 < softened);

        let mut shielded = battle();
        shielded
            .combatant_mut(WOLF)
            .statuses
            .push(ActiveStatus::new(StatusKind::MagicBarrier, Some(1000)));
        assert_eq!(pulse(&mut shielded).0, softened / 2);

        let mut windy = battle();
        windy.combatant_mut(WOLF).element = crate::test_support::attuned(Element::Wind);
        let (lost, events) = pulse(&mut windy);
        assert!(lost > softened, "{lost}");
        assert!(events.contains(&BattleEvent::BurnDamaged {
            target: WOLF,
            amount: lost,
            affinity: Some(crate::action::Affinity::Weak),
        }));

        let mut watery = battle();
        watery.combatant_mut(WOLF).element = crate::test_support::attuned(Element::Water);
        assert!(pulse(&mut watery).0 < softened);
    }

    #[test]
    fn a_boss_never_takes_stun_silence_or_exhaust_even_when_diseased() {
        let mut boss = fighter("wolf");
        boss.rank = crate::setup::MonsterRank::Boss;
        let setup = catalog_setup(vec![fighter("hero")], vec![boss]);
        let mut battle = Battle::new(setup, 9, PartyControl::Player).unwrap();
        let mut events = Vec::new();
        battle.place_status(WOLF, sure(StatusKind::Disease, 600), false, &mut events);
        for status in [StatusKind::Stun, StatusKind::Silence, StatusKind::Exhaust] {
            battle.inflict(HERO, WOLF, sure(status, 100), 255, &mut events);
            assert!(!battle.combatant(WOLF).unwrap().has_status(status));
        }
        battle.inflict(HERO, WOLF, sure(StatusKind::Slow, 100), 255, &mut events);
        assert!(battle.combatant(WOLF).unwrap().has_status(StatusKind::Slow));
    }

    #[test]
    fn disease_lets_an_immune_status_through_for_a_quarter_of_its_time() {
        let mut battle = battle();
        battle.combatant_mut(WOLF).status_immunities = vec![StatusKind::Poison];
        let mut events = Vec::new();
        battle.inflict(HERO, WOLF, sure(StatusKind::Poison, 400), 255, &mut events);
        assert!(
            !battle
                .combatant(WOLF)
                .unwrap()
                .has_status(StatusKind::Poison)
        );

        battle.place_status(WOLF, sure(StatusKind::Disease, 600), false, &mut events);
        battle.inflict(HERO, WOLF, sure(StatusKind::Poison, 400), 255, &mut events);

        let poison = battle
            .combatant(WOLF)
            .unwrap()
            .status(StatusKind::Poison)
            .copied();
        assert_eq!(
            poison.and_then(|p| p.timer).map(|t| t.remaining_ticks),
            Some(100)
        );
    }

    #[test]
    fn disease_passes_to_an_ally_when_its_carrier_falls() {
        let mut battle = battle();
        let mut events = Vec::new();
        battle.place_status(WOLF, sure(StatusKind::Disease, 600), false, &mut events);
        battle.pass_disease(WOLF, &mut events);

        assert!(
            battle
                .combatant(OTHER_WOLF)
                .unwrap()
                .has_status(StatusKind::Disease)
        );
    }

    #[test]
    fn an_unbreakable_oath_stops_hostile_statuses_but_not_an_allys() {
        let mut battle = battle();
        let mut events = Vec::new();
        battle.place_status(
            WOLF,
            sure(StatusKind::UnbreakableOath, 600),
            false,
            &mut events,
        );
        battle.inflict(HERO, WOLF, sure(StatusKind::Slow, 100), 255, &mut events);
        battle.inflict(
            OTHER_WOLF,
            WOLF,
            sure(StatusKind::Haste, 100),
            0,
            &mut events,
        );

        let wolf = battle.combatant(WOLF).unwrap();
        assert!(!wolf.has_status(StatusKind::Slow));
        assert!(wolf.has_status(StatusKind::Haste));
    }

    #[test]
    fn an_arcane_barrier_drains_mp_and_fades_when_mp_runs_out() {
        let mut battle = battle();
        battle.combatant_mut(HERO).mp = 15;
        let mut events = Vec::new();
        let barrier = Placement {
            potency: 10,
            ..Placement::plain(StatusKind::ArcaneBarrier, None)
        };
        battle.place_status(HERO, barrier, false, &mut events);
        for _ in 0..DRAIN_INTERVAL_TICKS {
            battle.tick_statuses(&mut events);
        }
        assert_eq!(battle.combatant(HERO).unwrap().mp(), 5);
        for _ in 0..DRAIN_INTERVAL_TICKS {
            battle.tick_statuses(&mut events);
        }
        let hero = battle.combatant(HERO).unwrap();
        assert_eq!(hero.mp(), 0);
        assert!(!hero.has_status(StatusKind::ArcaneBarrier));
    }

    #[test]
    fn blessing_raises_max_hp_and_gives_it_back_when_it_ends() {
        let mut battle = battle();
        let before = battle.combatant(HERO).unwrap().stats.max_hp;
        let mut events = Vec::new();
        let blessing = Placement {
            potency: 40,
            ..sure(StatusKind::Blessing, 300)
        };
        battle.place_status(HERO, blessing, false, &mut events);
        let blessed = battle.combatant(HERO).unwrap();
        assert!(blessed.stats.max_hp > before);
        assert_eq!(blessed.hp(), 300, "current HP stays");

        battle.end_status(
            HERO,
            StatusKind::Blessing,
            StatusEndReason::Expired,
            &mut events,
        );
        assert_eq!(battle.combatant(HERO).unwrap().stats.max_hp, before);
    }

    #[test]
    fn a_sacred_veil_stops_one_hostile_status_a_charge_and_holds_four_at_most() {
        let mut battle = battle();
        let mut events = Vec::new();
        battle.place_status(
            HERO,
            Placement {
                potency: 9,
                ..Placement::plain(StatusKind::SacredVeil, None)
            },
            false,
            &mut events,
        );
        assert_eq!(
            battle
                .combatant(HERO)
                .unwrap()
                .potency(StatusKind::SacredVeil),
            4
        );
        battle
            .combatant_mut(HERO)
            .statuses
            .retain(|s| s.kind != StatusKind::SacredVeil);
        battle.place_status(
            HERO,
            Placement {
                potency: 2,
                ..Placement::plain(StatusKind::SacredVeil, None)
            },
            false,
            &mut events,
        );
        for _ in 0..2 {
            battle.inflict(WOLF, HERO, sure(StatusKind::Poison, 100), 100, &mut events);
        }
        let hero = battle.combatant(HERO).unwrap();
        assert!(!hero.has_status(StatusKind::Poison));
        assert!(!hero.has_status(StatusKind::SacredVeil));
        battle.combatant_mut(HERO).stats.attributes.luck = 0;
        battle.inflict(WOLF, HERO, sure(StatusKind::Poison, 100), 100, &mut events);
        assert!(
            battle
                .combatant(HERO)
                .unwrap()
                .has_status(StatusKind::Poison)
        );
    }

    #[test]
    fn serenity_gives_back_a_share_of_max_mp_every_pulse() {
        let mut battle = battle();
        battle.combatant_mut(HERO).mp = 0;
        let mut events = Vec::new();
        battle.place_status(
            HERO,
            Placement {
                potency: 10,
                ..sure(StatusKind::Serenity, 600)
            },
            false,
            &mut events,
        );
        for _ in 0..PULSE_INTERVAL_TICKS {
            battle.tick_statuses(&mut events);
        }
        // 10% of the fixture's 50 MP.
        assert_eq!(battle.combatant(HERO).unwrap().mp(), 5);
    }

    #[test]
    fn steadfast_raises_defense_and_wards_off_statuses() {
        let mut battle = battle();
        let before = battle.defense_of(HERO, true, 0);
        let mut events = Vec::new();
        battle.place_status(
            HERO,
            Placement {
                potency: 100,
                ..sure(StatusKind::Steadfast, 600)
            },
            false,
            &mut events,
        );
        assert!(battle.defense_of(HERO, true, 0) > before);
        battle.combatant_mut(HERO).stats.attributes.luck = 0;
        for _ in 0..10 {
            battle.inflict(WOLF, HERO, sure(StatusKind::Poison, 100), 100, &mut events);
        }
        assert!(
            !battle
                .combatant(HERO)
                .unwrap()
                .has_status(StatusKind::Poison)
        );
    }
}
