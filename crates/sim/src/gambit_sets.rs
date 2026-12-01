//! Gambit sets the bot switches between by fight, like a player who keeps a
//! few saved sets. One spell of a much stronger foe can take most of a
//! hero's HP, so healing at 30–40% comes too late; how to heal earlier
//! depends on the fight:
//! - a race (a strong foe to wear down, as the Water Elemental before its
//!   escape): roles, the toughest hero heals while the others fight;
//! - a siege (a strong leader with servants, as the injured Lich): every
//!   hero heals early, one at a time.

use std::collections::BTreeMap;

use engine::{ActionId, Ai, AiAct, BattleSetup, Effect, GambitCondition, ItemId};

/// A saved set of gambits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum GambitSet {
    /// The class's own gambits.
    Common,
    /// Roles: the toughest hero heals early, the others only fight.
    Boss,
    /// Every hero heals early (one at a time, the engine's rule).
    Survival,
}

/// Early healing: Hi-Potion below this share of HP, Potion below the
/// second, Ether below the third share of MP. Measured against the Water
/// Elemental, these beat 50 / 60 / 30.
const EARLY: (u8, u8, u8) = (60, 70, 40);

/// Heroes who heal in the Boss set: the toughest one. Against the Water
/// Elemental, one healer beat two taking turns (more damage reaches it).
const HEALERS: usize = 1;

/// A foe this many levels above the party's best calls for a set.
const BOSS_GAP: u8 = 5;
/// Several foes this many levels above the party's best are a siege.
const SIEGE_GAP: u8 = 10;

/// Whether the gambit gives back HP (a cure spell, a potion), by what its
/// action does.
fn heals_hp(
    gambit: &engine::Gambit,
    actions: &BTreeMap<ActionId, engine::ActionDef>,
    items: &BTreeMap<ItemId, engine::ItemDef>,
) -> bool {
    let action = match &gambit.act {
        AiAct::Action { id } => Some(id),
        AiAct::Item { id } => items.get(id).map(|item| &item.action),
        AiAct::Attack => None,
    };
    action
        .and_then(|id| actions.get(id))
        .is_some_and(|def| matches!(def.effect, Effect::Heal { .. } | Effect::RestoreHp { .. }))
}

impl GambitSet {
    /// The set a fight calls for: Survival against several foes far above
    /// the party (a siege), Boss against a leader or a foe well above it (a
    /// race), Common otherwise.
    pub(crate) fn for_battle(setup: &BattleSetup) -> Self {
        let level = |members: &[engine::CombatantSetup]| {
            members.iter().map(|m| m.stats.level).max().unwrap_or(1)
        };
        let party = level(&setup.encounter.party);
        let foes = level(&setup.encounter.enemies);
        let several = setup.encounter.enemies.len() > 1;
        let leader = setup.encounter.enemies.iter().any(|e| e.leader);
        if several && foes >= party.saturating_add(SIEGE_GAP) {
            Self::Survival
        } else if leader || foes >= party.saturating_add(BOSS_GAP) {
            Self::Boss
        } else {
            Self::Common
        }
    }

    /// Applies the set: early healing thresholds (never lower than the
    /// class's); in the Boss set only the toughest hero keeps its HP healing
    /// lines, the others fight (they still revive a fallen ally).
    pub(crate) fn apply(self, setup: &mut BattleSetup) {
        if self == Self::Common {
            return;
        }
        let (hi_potion, potion, ether) = EARLY;
        let mut by_toughness: Vec<usize> = (0..setup.encounter.party.len()).collect();
        by_toughness.sort_by_key(|&i| std::cmp::Reverse(setup.encounter.party[i].stats.max_hp));
        let healers: Vec<usize> = match self {
            Self::Boss => by_toughness.into_iter().take(HEALERS).collect(),
            _ => by_toughness,
        };
        let (actions, items) = (setup.actions.clone(), setup.items.clone());
        for (index, member) in setup.encounter.party.iter_mut().enumerate() {
            let Some(Ai::Gambits(gambits)) = &mut member.ai else {
                continue;
            };
            if !healers.contains(&index) {
                gambits.retain(|gambit| !heals_hp(gambit, &actions, &items));
                continue;
            }
            for gambit in gambits {
                let AiAct::Item { id } = &gambit.act else {
                    continue;
                };
                let wanted = match id.as_str() {
                    "strong-health-potion" => hi_potion,
                    "health-potion" | "light-health-potion" => potion,
                    "mana-potion" | "light-mana-potion" => ether,
                    _ => continue,
                };
                match &mut gambit.when {
                    GambitCondition::HpBelow { percent } | GambitCondition::MpBelow { percent } => {
                        *percent = (*percent).max(wanted);
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// The Water Elemental scenario at `level`.
    fn elemental_at(level: u8) -> BattleSetup {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = content::Content::load(&root.join("content")).unwrap();
        let world = content.load_world(&root.join("content")).unwrap();
        let scenario =
            content::load_scenario(&root.join("sandbox/ch1-water-elemental.json")).unwrap();
        content.battle_setup(scenario.encounter(&world, Some(level)).unwrap())
    }

    /// The Potion threshold of the toughest hero (the healer of a set).
    fn potion_threshold(setup: &BattleSetup) -> Option<u8> {
        let toughest = setup
            .encounter
            .party
            .iter()
            .max_by_key(|m| m.stats.max_hp)?;
        let Some(Ai::Gambits(gambits)) = &toughest.ai else {
            return None;
        };
        gambits.iter().find_map(|g| match (&g.act, &g.when) {
            (AiAct::Item { id }, GambitCondition::HpBelow { percent })
                if id.as_str() == "health-potion" =>
            {
                Some(*percent)
            }
            _ => None,
        })
    }

    #[test]
    fn a_strong_foe_alone_is_a_race_and_a_strong_band_a_siege() {
        let set = |setup: &BattleSetup| GambitSet::for_battle(setup);
        // Alone, far above: a race.
        assert_eq!(set(&elemental_at(16)), GambitSet::Boss);
        assert_eq!(set(&elemental_at(26)), GambitSet::Boss);
        assert_eq!(set(&elemental_at(40)), GambitSet::Common);
        let mut siege = elemental_at(16);
        let second = siege.encounter.enemies[0].clone();
        siege.encounter.enemies.push(second);
        assert_eq!(set(&siege), GambitSet::Survival);
    }

    #[test]
    fn a_set_heals_earlier_and_common_keeps_the_class_gambits() {
        let mut setup = elemental_at(16);
        let class = potion_threshold(&setup);
        GambitSet::Common.apply(&mut setup);
        assert_eq!(potion_threshold(&setup), class);

        GambitSet::Survival.apply(&mut setup);
        assert_eq!(potion_threshold(&setup), Some(70));
    }

    #[test]
    fn in_a_siege_every_hero_keeps_healing() {
        let mut setup = elemental_at(16);
        GambitSet::Survival.apply(&mut setup);

        for member in &setup.encounter.party {
            let Some(Ai::Gambits(gambits)) = &member.ai else {
                continue;
            };
            assert!(
                gambits
                    .iter()
                    .any(|g| heals_hp(g, &setup.actions, &setup.items))
            );
        }
    }

    #[test]
    fn in_a_race_only_the_toughest_hero_heals_and_the_others_fight() {
        let mut setup = elemental_at(16);
        GambitSet::Boss.apply(&mut setup);
        let heals = |index: usize| {
            let Some(Ai::Gambits(gambits)) = &setup.encounter.party[index].ai else {
                return false;
            };
            gambits
                .iter()
                .any(|g| heals_hp(g, &setup.actions, &setup.items))
        };
        let toughest = (0..setup.encounter.party.len())
            .max_by_key(|&i| setup.encounter.party[i].stats.max_hp)
            .unwrap();

        for index in 0..setup.encounter.party.len() {
            assert_eq!(heals(index), index == toughest, "hero {index}");
        }
    }
}
