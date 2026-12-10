//! Why a blow does what it does: the steps of the damage formula between
//! two combatants, as a battle takes them, without the rolls. For the wiki's
//! damage calculator, which shows each step; the battle itself runs the same
//! numbers (`Battle::math_of`), so the two never part ways.

use serde::Serialize;

use crate::action::{ActionDef, Affinity};
use crate::battle::Battle;
use crate::combatant::Combatant;
use crate::damage::{FULL_BP, with_variance};
use crate::effects::{BlowMath, Delivery, ElementPart, finish};
use crate::element::Element;
use crate::ids::{CombatantId, Side};
use crate::setup::CombatantSetup;

/// The steps of one blow from a striker to a target.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of one blow, shown as they are, not states of a machine"
)]
pub struct BlowSteps {
    /// A physical blow (else a spell).
    pub physical: bool,
    /// The element it strikes with.
    pub element: Option<Element>,
    /// The striker's Attack (or Magic Attack) for it.
    pub attack: u32,
    /// The action's power.
    pub power: u16,
    /// The Defense (or Magic Defense) it meets, after what it ignores.
    pub defense: u16,
    /// Attack and power through the defense.
    pub after_defense: u32,
    /// Percent the striker's side gives: element boosts, buffs, passives,
    /// marks on the target (100: nothing).
    pub bonus_percent: u32,
    /// Percent of what the action says it deals (a secondary attribute).
    pub skill_percent: u32,
    /// Percent the size table gives (weapon kind against the target's size).
    pub size_percent: u32,
    /// Percent the skill's weakness bonus gives.
    pub weakness_percent: u32,
    /// Half for an Ignite with no Burn to take in.
    pub unlit: bool,
    /// What the elemental table does: weak, resist or immune (`None`:
    /// plain).
    pub affinity: Option<Affinity>,
    /// Percent the elemental table leaves (100 when plain).
    pub element_percent: u32,
    /// The target drinks the element in: it heals.
    pub absorbs: bool,
    /// The target is immune to the action's kind.
    pub immune: bool,
    /// A Barrier (or Magic Barrier) halves it.
    pub barrier: bool,
    /// Percent the target is spared (wards, an aura, an oath, each taking
    /// its share of what is left).
    pub cut_percent: u8,
    /// Chance to land, for a blow the target can evade.
    pub hit_percent: Option<u8>,
    /// The target's chance of a perfect dodge (0 when it cannot).
    pub dodge_percent: u8,
    /// Blows in the action.
    pub hits: u8,
    /// Lowest and highest roll of one blow (no critical).
    pub min: u32,
    /// Highest roll.
    pub max: u32,
    /// A physical blow's critical (or a spell's echo).
    pub extra: Option<ExtraHit>,
    /// What one use deals on average: every blow at its chance to land, a
    /// critical in its place or an echo on top at its chance.
    pub average: u32,
}

impl BlowSteps {
    /// What one use deals on average: every blow at its chance to land and
    /// not to be dodged, the
    /// middle of each roll, a critical (which takes the blow's place) or an
    /// echo (which comes on top) at its chance. Nothing to a target immune
    /// to it or that drinks it in.
    fn average_of(&self) -> u32 {
        if self.immune || self.absorbs {
            return 0;
        }
        let middle = |min: u32, max: u32| u64::midpoint(u64::from(min), u64::from(max));
        let plain = middle(self.min, self.max);
        // In hundredths of a percent squared: blow × chance × hit.
        let blow = match self.extra {
            None => plain * 100,
            Some(extra) => {
                let chance = u64::from(extra.percent);
                let bonus = middle(extra.min, extra.max);
                if extra.echo {
                    plain * 100 + bonus * chance
                } else {
                    plain * (100 - chance) + bonus * chance
                }
            }
        };
        let lands = u64::from(self.hit_percent.unwrap_or(100));
        let kept = 100 - u64::from(self.dodge_percent.min(100));
        let total = blow * u64::from(self.hits) * lands * kept;
        u32::try_from((total + 500_000) / 1_000_000).unwrap_or(u32::MAX)
    }
}

/// A critical blow, or a spell's echo: its chance and its damage.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraHit {
    /// An echo (else a critical).
    pub echo: bool,
    /// Chance, percent.
    pub percent: u8,
    /// Its damage, percent of the plain blow.
    pub damage_percent: u32,
    /// Lowest roll.
    pub min: u32,
    /// Highest roll.
    pub max: u32,
}

/// The steps of `def` from `user` (on `user_side`) against `target`, both
/// fresh (full HP, no statuses); `None` for an action that deals no damage.
#[must_use]
pub fn explain_against(
    user: &CombatantSetup,
    user_side: Side,
    def: &ActionDef,
    target: &CombatantSetup,
) -> Option<BlowSteps> {
    let target_side = match user_side {
        Side::Party => Side::Enemies,
        Side::Enemies => Side::Party,
    };
    let battle = Battle::bare(vec![
        Combatant::new(CombatantId(0), user_side, user.clone(), false),
        Combatant::new(CombatantId(1), target_side, target.clone(), false),
    ]);
    battle.blow_steps(CombatantId(0), CombatantId(1), def)
}

impl Battle {
    /// [`explain_against`] between two combatants of this battle.
    fn blow_steps(
        &self,
        actor: CombatantId,
        target: CombatantId,
        def: &ActionDef,
    ) -> Option<BlowSteps> {
        let user = &self.combatants[usize::from(actor.0)];
        let defender = &self.combatants[usize::from(target.0)];
        let delivery = Delivery::of(def, &user.stats.attributes);
        let (math, power) = self.math_of(actor, target, def, delivery)?;
        let range = |math: &BlowMath, critical_bp: Option<u64>| {
            let roll = |r| {
                let modifiers = crate::effects::Modifiers {
                    critical_bp,
                    ..math.modifiers
                };
                u32::try_from(math.cut(finish(with_variance(math.raw, r), modifiers)))
                    .unwrap_or(u32::MAX)
            };
            (roll(0), roll(255))
        };
        let (min, max) = range(&math, None);
        let extra = if math.physical {
            let (percent, bp) = self.critical_odds(actor, defender.stats.level, delivery);
            let (min, max) = range(&math, Some(bp));
            Some(ExtraHit {
                echo: false,
                percent,
                damage_percent: percent_of_bp(bp),
                min,
                max,
            })
        } else if def.effect.echoes() {
            let (percent, bp) = self.echo_odds(actor, target, def);
            let (echo, _) = self.math_of(actor, target, def, delivery.weakened(bp))?;
            let (min, max) = range(&echo, None);
            Some(ExtraHit {
                echo: true,
                percent,
                damage_percent: percent_of_bp(bp),
                min,
                max,
            })
        } else {
            None
        };
        let (affinity, element_percent) = match math.elemental {
            Ok(ElementPart::Plain) => (None, 100),
            Ok(ElementPart::Immune) => (Some(Affinity::Immune), 0),
            Ok(ElementPart::Scaled(ratio)) => (math.modifiers.affinity(), ratio_percent(ratio)),
            Err(ratio) => (None, ratio_percent(ratio)),
        };
        let mut steps = BlowSteps {
            physical: math.physical,
            element: math.element,
            attack: math.attack,
            power,
            defense: math.defense,
            after_defense: u32::try_from(math.after_defense).unwrap_or(u32::MAX),
            bonus_percent: u32::try_from(math.bonus).unwrap_or(u32::MAX),
            skill_percent: percent_of_bp(delivery.amount_bp),
            size_percent: u32::try_from(math.size).unwrap_or(u32::MAX),
            weakness_percent: u32::try_from(math.weakness).unwrap_or(u32::MAX),
            unlit: math.unlit,
            affinity,
            element_percent,
            absorbs: math.elemental.is_err(),
            immune: def.effect.deals_damage() && defender.immune_to.contains(&def.category),
            barrier: math.modifiers.barrier,
            cut_percent: u8::try_from(100 - u32::from(math.kept_bp) / 100).unwrap_or(0),
            hit_percent: (math.physical && !delivery.sure_hit)
                .then(|| self.hit_bp(actor, target, math.modifiers.distracted))
                .flatten()
                .map(|bp| u8::try_from(bp / 100).unwrap_or(100)),
            dodge_percent: self
                .dodge_bp(actor, target, math.modifiers.distracted)
                .map_or(0, |bp| u8::try_from(bp / 100).unwrap_or(100)),
            hits: def.hits.max(1),
            min,
            max,
            extra,
            average: 0,
        };
        steps.average = steps.average_of();
        Some(steps)
    }
}

fn percent_of_bp(bp: u64) -> u32 {
    u32::try_from(bp * 100 / FULL_BP).unwrap_or(u32::MAX)
}

fn ratio_percent(ratio: crate::element::Ratio) -> u32 {
    u32::try_from(ratio.of(100)).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PartyControl;
    use crate::event::BattleEvent;
    use crate::ids::ActionId;
    use crate::test_support::{catalog_setup, fighter};

    #[test]
    fn every_blow_of_a_battle_falls_in_the_explained_range() {
        let mut hero = fighter("hero");
        hero.stats.attributes.luck = 1;
        let wolf = fighter("wolf");
        let setup = catalog_setup(vec![hero.clone()], vec![wolf.clone()]);
        let fire = setup.actions[&ActionId::new("fire")].clone();
        let steps = explain_against(&hero, Side::Party, &fire, &wolf).unwrap();
        assert!(!steps.physical);
        assert_eq!(steps.attack, hero.stats.magic_attack());
        assert!(steps.min > 0 && steps.min <= steps.max);

        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        for _ in 0..40 {
            battle.combatant_mut(CombatantId(1)).hp = 300;
            let mut events = Vec::new();
            let delivery = Delivery::of(&fire, &hero.stats.attributes);
            battle.apply_effect(
                CombatantId(0),
                CombatantId(1),
                &fire.effect,
                delivery,
                &mut events,
            );
            let echo = steps.extra.unwrap();
            for event in events {
                if let BattleEvent::Damaged { amount, .. } = event {
                    let plain = (steps.min..=steps.max).contains(&amount);
                    assert!(plain || (echo.min..=echo.max).contains(&amount), "{amount}");
                }
            }
        }
    }

    #[test]
    fn the_average_weighs_the_hit_chance_and_a_critical_in_place_of_the_blow() {
        let steps = BlowSteps {
            min: 90,
            max: 110,
            hits: 2,
            hit_percent: Some(50),
            extra: Some(ExtraHit {
                echo: false,
                percent: 10,
                damage_percent: 200,
                min: 190,
                max: 210,
            }),
            ..plain_steps()
        };
        // (100 × 90% + 200 × 10%) × 2 blows × 50%.
        assert_eq!(steps.average_of(), 110);

        let echo = BlowSteps {
            extra: steps.extra.map(|extra| ExtraHit {
                echo: true,
                ..extra
            }),
            hit_percent: None,
            hits: 1,
            ..steps
        };
        // An echo comes on top: 100 + 200 × 10%.
        assert_eq!(echo.average_of(), 120);
        assert_eq!(
            BlowSteps {
                immune: true,
                ..steps
            }
            .average_of(),
            0
        );
    }

    fn plain_steps() -> BlowSteps {
        BlowSteps {
            physical: true,
            element: None,
            attack: 0,
            power: 0,
            defense: 0,
            after_defense: 0,
            bonus_percent: 100,
            skill_percent: 100,
            size_percent: 100,
            weakness_percent: 100,
            unlit: false,
            affinity: None,
            element_percent: 100,
            absorbs: false,
            immune: false,
            barrier: false,
            cut_percent: 0,
            hit_percent: None,
            dodge_percent: 0,
            hits: 1,
            min: 0,
            max: 0,
            extra: None,
            average: 0,
        }
    }

    #[test]
    fn a_physical_blow_tells_its_hit_chance_and_its_critical() {
        let hero = fighter("hero");
        let wolf = fighter("wolf");
        let setup = catalog_setup(vec![hero.clone()], vec![wolf.clone()]);
        let attack = &setup.actions[&ActionId::new("attack")];
        let steps = explain_against(&hero, Side::Party, attack, &wolf).unwrap();
        assert!(steps.physical);
        assert!(steps.hit_percent.is_some());
        let critical = steps.extra.unwrap();
        assert!(!critical.echo);
        assert!(critical.min > steps.min);
    }
}
