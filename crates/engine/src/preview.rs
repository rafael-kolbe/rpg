//! What an action would do, as its user sees it: the numbers shown over a
//! target while the player aims, and what the gambits weigh.
//!
//! A user knows its own side fully. Of a foe it knows what shows (HP,
//! statuses), but its attributes, weaknesses, resistances and immunities only
//! once the foe is analyzed ([`StatusKind::Analyzed`]): before that the
//! player sees no numbers over it, and the gambits judge as if it had no
//! defense, no evasion and no affinity. Critical hits and Guard are left out:
//! they are luck, not the formula.

use serde::{Deserialize, Serialize};

use crate::action::{ActionCategory, ActionDef, Effect, TargetRule};
use crate::battle::{Battle, CommandKind};
use crate::combatant::{Combatant, Strike};
use crate::damage::{
    MAX_DAMAGE, after_defense, hit_chance_bp, scale, status_chance, with_variance,
};
use crate::effects::{Delivery, ElementPart, Modifiers, elemental_part, finish};
use crate::element::{Attunement, Element};
use crate::ids::CombatantId;
use crate::stats::Stats;
use crate::status::StatusKind;

/// What an action would do to one target.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Preview {
    /// HP it would take, between the lowest and the highest roll.
    Damage {
        /// Lowest roll.
        min: u32,
        /// Highest roll.
        max: u32,
        /// Chance to hit, for a physical blow the target can dodge.
        hit_percent: Option<u8>,
    },
    /// HP a blow would give back instead of taking (the target absorbs its
    /// element). Healing itself shows no number before it lands.
    Heal {
        /// HP.
        amount: u32,
    },
    /// HP the target would come back with.
    Revive {
        /// HP.
        hp: u32,
    },
    /// The chance the status takes hold (always 100 on an ally; 0 on a foe
    /// known to be immune).
    Status {
        /// The status.
        status: StatusKind,
        /// Chance, in percent.
        percent: u8,
    },
}

/// A [`Preview`] on one target.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetPreview {
    /// Who.
    pub target: CombatantId,
    /// What it would do there.
    pub preview: Preview,
}

impl Battle {
    /// What `kind` from `actor` would do to `target` (a single-target
    /// action), or to everyone it reaches (the others). Empty when the action
    /// has no number to show (Steal, a cure of statuses) or nobody to reach.
    #[must_use]
    pub fn preview(
        &self,
        actor: CombatantId,
        kind: &CommandKind,
        target: Option<CombatantId>,
    ) -> Vec<TargetPreview> {
        let Some(user) = self.combatant(actor) else {
            return Vec::new();
        };
        if let CommandKind::Item { id } = kind
            && !self.items.contains_key(id)
        {
            return Vec::new();
        }
        let (action, _) = self.action_of(actor, kind);
        let Some(def) = self.def_of(actor, &action) else {
            return Vec::new();
        };
        self.combatants
            .iter()
            .filter(|c| self.is_eligible(actor, def, c.id))
            // Nothing shows over a foe that was not analyzed.
            .filter(|c| known(user, c).is_open())
            .filter(|c| match def.target {
                TargetRule::SingleEnemy | TargetRule::SingleAlly | TargetRule::OtherAlly => {
                    Some(c.id) == target
                }
                TargetRule::User => c.id == actor,
                TargetRule::AllEnemies | TargetRule::AllAllies | TargetRule::RandomEnemies => true,
            })
            .filter_map(|c| {
                let preview = preview_on(user, def, c)?;
                Some(TargetPreview {
                    target: c.id,
                    preview,
                })
            })
            .collect()
    }
}

/// What `def` from `user` would do to `target`, as far as `user` knows
/// `target` ([`known`]).
pub(crate) fn preview_on(user: &Combatant, def: &ActionDef, target: &Combatant) -> Option<Preview> {
    preview_with(user, def, target, known(user, target))
}

fn preview_with(
    user: &Combatant,
    def: &ActionDef,
    target: &Combatant,
    known: Knowledge,
) -> Option<Preview> {
    let delivery = Delivery::of(def, &user.stats.attributes);
    match &def.effect {
        Effect::PhysicalDamage { power, element } => {
            let ignore = u16::from(
                def.shape
                    .ignore_defense
                    .saturating_add(user.stats.equipment.ignore_defense)
                    .min(100),
            );
            let defense = known
                .stats()
                .map_or(0, |stats| {
                    u16::try_from(u32::from(stats.defense()) * u32::from(100 - ignore) / 100)
                        .unwrap_or(u16::MAX)
                });
            let strike = if def.category == ActionCategory::Attack
                && (element.is_some() || user.attacks_with_an_element())
            {
                Strike::Elemental
            } else {
                Strike::Neutral
            };
            let raw = after_defense(user.blow_attack(strike, def.melee), *power, defense);
            let size = crate::size::size_percent(user.stats.equipment.weapon, target.size, 0);
            let raw = raw * u64::from(size) / 100;
            let raw = scale(raw, delivery.amount_bp);
            let can_evade =
                !target.has_status(StatusKind::Sleep) && !target.has_status(StatusKind::Distracted);
            let hit_percent = known.stats().filter(|_| can_evade).map(|stats| {
                let mut precision = user.stats.precision(user.potency(StatusKind::EagleEye));
                if user.has_status(StatusKind::Blind) {
                    precision = crate::effects::blinded(precision);
                }
                let evasion = stats.evasion(target.potency(StatusKind::LightStep));
                u8::try_from(hit_chance_bp(precision, evasion) / 100).unwrap_or(100)
            });
            Some(damage_preview(
                raw,
                target,
                *element,
                known,
                StatusKind::Barrier,
                hit_percent,
            ))
        }
        Effect::MagicalDamage { power, element } => {
            let raw = after_defense(
                user.blow_attack(Strike::Magical, def.melee),
                *power,
                known.stats().map_or(0, Stats::magic_defense),
            );
            let raw = scale(raw, delivery.amount_bp);
            Some(damage_preview(
                raw,
                target,
                *element,
                known,
                StatusKind::MagicBarrier,
                None,
            ))
        }
        Effect::Revive { hp_percent } => Some(Preview::Revive {
            hp: clamp_u32((u64::from(target.stats.max_hp) * u64::from(*hp_percent) / 100).max(1)),
        }),
        Effect::ApplyStatus {
            status, accuracy, ..
        } => {
            let percent = if target.side == user.side {
                100
            } else if known.immune_to(*status) {
                0
            } else {
                let luck = known.stats().map_or(0, |stats| stats.attributes.luck);
                let accuracy = u8::try_from(scale(u64::from(*accuracy), delivery.chance_bp))
                    .unwrap_or(u8::MAX);
                status_chance(accuracy, luck)
            };
            Some(Preview::Status {
                status: *status,
                percent,
            })
        }
        Effect::TrueDamage { percent } => Some(true_damage_preview(target, *percent)),
        Effect::RemoveStatus { .. }
        | Effect::ApplyRandomStatuses { .. }
        // Healing shows no number before it lands (a potion's is a roll).
        | Effect::Heal { .. }
        | Effect::RestoreHp { .. }
        | Effect::RestoreMp { .. }
        | Effect::DrainMp { .. }
        | Effect::GiveMp { .. }
        | Effect::Dispel { .. }
        | Effect::Identify
        | Effect::Devour
        | Effect::Steal { .. }
        | Effect::Flee
        | Effect::Reanimate { .. }
        | Effect::Summon { .. } => None,
    }
}

/// True Damage: its share of the current HP, sure.
fn true_damage_preview(target: &Combatant, percent: u8) -> Preview {
    let amount = u32::try_from(u64::from(target.hp) * u64::from(percent) / 100).unwrap_or(u32::MAX);
    Preview::Damage {
        min: amount,
        max: amount,
        hit_percent: None,
    }
}

/// The damage a hit would do, with the modifiers known before the roll: the
/// element (when the target's is known), the barrier against this kind of
/// damage, Distracted. A target known to absorb the element shows the HP it
/// would drink.
fn damage_preview(
    raw: u64,
    target: &Combatant,
    element: Option<Element>,
    known: Knowledge,
    barrier: StatusKind,
    hit_percent: Option<u8>,
) -> Preview {
    let elemental = match known.attunement() {
        Some(defense) => match elemental_part(element, defense) {
            Ok(part) => part,
            Err(share) => {
                return Preview::Heal {
                    amount: clamp_u32(share.of(with_variance(raw, 255)).clamp(1, MAX_DAMAGE)),
                };
            }
        },
        None => ElementPart::Plain,
    };
    let modifiers = Modifiers {
        elemental,
        barrier: target.has_status(barrier),
        distracted: target.has_status(StatusKind::Distracted),
        ..Modifiers::default()
    };
    range(raw, modifiers, hit_percent)
}

/// The damage of the lowest and the highest roll.
fn range(raw: u64, modifiers: Modifiers, hit_percent: Option<u8>) -> Preview {
    Preview::Damage {
        min: clamp_u32(finish(with_variance(raw, 0), modifiers)),
        max: clamp_u32(finish(with_variance(raw, 255), modifiers)),
        hit_percent,
    }
}

fn clamp_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// What a viewer knows of a target's attributes, affinities and immunities:
/// all of an ally's, a foe's once analyzed, nothing of a foe before.
#[derive(Clone, Copy)]
pub(crate) struct Knowledge<'a>(Option<&'a Combatant>);

impl<'a> Knowledge<'a> {
    /// Whether anything is known.
    pub(crate) fn is_open(self) -> bool {
        self.0.is_some()
    }

    /// The target's stats, when known.
    fn stats(self) -> Option<&'a Stats> {
        self.0.map(|c| &c.stats)
    }

    /// The element it defends with, when known.
    pub(crate) fn attunement(self) -> Option<Attunement> {
        self.0.map(Combatant::attunement)
    }

    /// Whether it is known that actions of `category` cannot hurt it.
    pub(crate) fn shrugs_off(self, category: ActionCategory) -> bool {
        self.0.is_some_and(|c| c.immune_to.contains(&category))
    }

    /// Whether it is known to be immune to `status`.
    pub(crate) fn immune_to(self, status: StatusKind) -> bool {
        self.0
            .is_some_and(|c| c.status_immunities.contains(&status))
    }
}

/// What `viewer` knows of `target` ([`Knowledge`]).
pub(crate) fn known<'a>(viewer: &Combatant, target: &'a Combatant) -> Knowledge<'a> {
    let open = target.side == viewer.side || target.has_status(StatusKind::Analyzed);
    Knowledge(open.then_some(target))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::PartyControl;
    use crate::ids::ActionId;
    use crate::test_support::{catalog_setup, fighter};

    fn fire_on(battle: &Battle, target: u8) -> Vec<TargetPreview> {
        let fire = CommandKind::Action {
            id: ActionId::new("fire"),
        };
        battle.preview(CombatantId(0), &fire, Some(CombatantId(target)))
    }

    fn analyze(battle: &mut Battle, id: u8) {
        battle.apply_status(CombatantId(id), StatusKind::Analyzed, None, &mut Vec::new());
    }

    #[test]
    fn numbers_and_weaknesses_show_only_once_the_foe_is_analyzed() {
        let mut weak = fighter("weak");
        // Fire beats Wind: 200% against level 1.
        weak.element = crate::test_support::attuned(Element::Wind);
        let setup = catalog_setup(vec![fighter("mage")], vec![fighter("wolf"), weak]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        assert_eq!(fire_on(&battle, 2), Vec::new());

        analyze(&mut battle, 1);
        analyze(&mut battle, 2);

        let [plain] = fire_on(&battle, 1)[..] else {
            panic!("no preview on the analyzed wolf");
        };
        let Preview::Damage { min, max, .. } = plain.preview else {
            panic!("fire shows no damage");
        };
        assert!(min < max, "the roll spreads the damage");
        assert_eq!(
            fire_on(&battle, 2)[0].preview,
            Preview::Damage {
                min: min * 2,
                max: max * 2,
                hit_percent: None
            }
        );
    }

    #[test]
    fn analysis_outlives_a_knockout() {
        let setup = catalog_setup(vec![fighter("mage")], vec![fighter("wolf")]);
        let mut battle = Battle::new(setup, 7, PartyControl::Player).unwrap();
        battle.apply_status(CombatantId(1), StatusKind::Analyzed, None, &mut Vec::new());

        battle.knock_out(CombatantId(1), &mut Vec::new());

        assert!(battle.combatants[1].has_status(StatusKind::Analyzed));
    }
}
