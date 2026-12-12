//! Fixtures shared by the engine's unit tests: a small action catalog and a
//! generic fighter. Gameplay content lives in `content/`, not here.

use std::collections::BTreeMap;

use crate::action::{ActionCategory, ActionDef, Effect, ItemDef, TargetRule};
use crate::ai::{Ai, AiAct, AiPhase, AiProfile, AiRule, Condition, TargetPick};
use crate::battle::Battle;
use crate::element::{Attunement, Element, ElementLevel};
use crate::event::BattleEvent;
use crate::ids::{ActionId, CombatantId, ItemId};
use crate::setup::{BattleSetup, CombatantSetup, Encounter, Opening};
use crate::stats::{Attributes, DefenseWeights, Equipment, Stats};
use crate::status::StatusKind;

/// Stats of `level`, with `agility` (the gauge speed) also as Dexterity.
pub(crate) fn stats(level: u8, agility: u16) -> Stats {
    Stats {
        level,
        max_hp: 300,
        max_mp: 50,
        attributes: Attributes {
            strength: 20,
            dexterity: agility,
            agility,
            vitality: 15,
            magic: 20,
            spirit: 15,
            luck: 10,
        },
        // Heavy armor (Defense 666, Magic Defense 552: 81% and 73% off)
        // keeps a blow near 20 HP of the 300, so a test's fight lasts long
        // enough to see what it is about.
        equipment: Equipment {
            armor_defense: 108,
            armor_magic_defense: 89,
            ..Equipment::default()
        },
        defense_weights: DefenseWeights::default(),
    }
}

/// Level 10, 300 HP, knows Fire and Cure, attacks when AI-driven.
pub(crate) fn fighter(name: &str) -> CombatantSetup {
    CombatantSetup {
        name: name.to_owned(),
        stats: stats(10, 50),
        attack: ActionId::new("attack"),
        actions: vec![ActionId::new("fire"), ActionId::new("cure")],
        element: Attunement::default(),
        items: BTreeMap::new(),
        immune_to: Vec::new(),
        element_boost: BTreeMap::new(),
        lines: Vec::new(),
        escape_offer: None,
        status_immunities: Vec::new(),
        size: crate::size::Size::Medium,
        race: None,
        rank: crate::setup::MonsterRank::Common,
        ranged: false,
        skills: BTreeMap::new(),
        passives: Vec::new(),
        ai: Some(Ai::Script(AiProfile {
            phases: vec![AiPhase {
                from_hp_percent: 100,
                rules: vec![AiRule {
                    when: Condition::Always,
                    weight: 1,
                    act: AiAct::Attack,
                    target: TargetPick::RandomOpponent,
                }],
            }],
        })),
        hp: None,
        mp: None,
        well_rested: None,
        guest: false,
        leader: false,
    }
}

fn action(category: ActionCategory, target: TargetRule, mp_cost: u16, effect: Effect) -> ActionDef {
    ActionDef {
        category,
        target,
        mp_cost,
        mp_per_target: false,
        effect,
        also: None,
        melee: false,
        hits: 1,
        secondary: None,
        shape: crate::action::Shape::default(),
    }
}

/// Cover, Devour, Reanimate (into the `skeleton` form), Steal, Run Away and
/// Call (a `skeleton`, up to 3 standing).
fn guardian_actions() -> [(ActionId, ActionDef); 6] {
    use ActionCategory as C;
    use TargetRule as T;

    [
        (
            ActionId::new("cover"),
            action(
                C::Technic,
                T::User,
                0,
                Effect::ApplyStatus {
                    status: StatusKind::Cover,
                    duration_ticks: Some(600),
                    accuracy: 100,
                    potency: 0,
                },
            ),
        ),
        (
            ActionId::new("devour"),
            action(C::Magic, T::SingleAlly, 0, Effect::Devour),
        ),
        (
            ActionId::new("raise"),
            action(
                C::Magic,
                T::AllAllies,
                0,
                Effect::Reanimate {
                    into: "skeleton".to_owned(),
                },
            ),
        ),
        (
            ActionId::new("steal"),
            action(C::Technic, T::SingleEnemy, 0, Effect::Steal { chance: 100 }),
        ),
        (
            ActionId::new("run-away"),
            action(C::Technic, T::User, 0, Effect::Flee),
        ),
        (
            ActionId::new("call"),
            action(
                C::Technic,
                T::User,
                0,
                Effect::Summon {
                    forms: vec!["skeleton".to_owned()],
                    up_to: 3,
                    count: 1,
                    single: Vec::new(),
                },
            ),
        ),
    ]
}

/// A close-range slash, a sweep that strikes two foes at random, and a
/// jolt that also paralyzes.
fn sky_actions() -> [(ActionId, ActionDef); 3] {
    use ActionCategory as C;
    use TargetRule as T;

    let blow = Effect::PhysicalDamage {
        power: 16,
        element: None,
    };
    [
        (
            ActionId::new("slash"),
            ActionDef {
                melee: true,
                ..action(C::Technic, T::SingleEnemy, 0, blow.clone())
            },
        ),
        (
            ActionId::new("sweep"),
            ActionDef {
                hits: 2,
                ..action(C::Technic, T::RandomEnemies, 0, blow.clone())
            },
        ),
        (
            ActionId::new("jolt"),
            ActionDef {
                also: Some(Box::new(Effect::ApplyStatus {
                    status: StatusKind::Paralyze,
                    duration_ticks: Some(150),
                    accuracy: 100,
                    potency: 0,
                })),
                ..action(C::Technic, T::SingleEnemy, 0, blow)
            },
        ),
    ]
}

pub(crate) fn catalog_setup(
    party: Vec<CombatantSetup>,
    enemies: Vec<CombatantSetup>,
) -> BattleSetup {
    use ActionCategory as C;
    use TargetRule as T;

    let mut actions = BTreeMap::from([
        (
            ActionId::new("attack"),
            ActionDef {
                melee: true,
                ..action(
                    C::Attack,
                    T::SingleEnemy,
                    0,
                    Effect::PhysicalDamage {
                        power: 0,
                        element: None,
                    },
                )
            },
        ),
        (
            ActionId::new("fire"),
            action(
                C::Magic,
                T::SingleEnemy,
                4,
                Effect::MagicalDamage {
                    power: 8,
                    element: Some(Element::Fire),
                },
            ),
        ),
        (
            ActionId::new("cure"),
            action(C::Magic, T::SingleAlly, 5, Effect::Heal { power: 2 }),
        ),
        (
            ActionId::new("haste"),
            action(
                C::Magic,
                T::SingleAlly,
                5,
                Effect::ApplyStatus {
                    status: StatusKind::Haste,
                    duration_ticks: Some(300),
                    accuracy: 100,
                    potency: 0,
                },
            ),
        ),
        (
            ActionId::new("potion"),
            action(
                C::Item,
                T::SingleAlly,
                0,
                Effect::RestoreHp {
                    amount: 100,
                    up_to: None,
                },
            ),
        ),
        (
            ActionId::new("revive-feather"),
            action(C::Item, T::SingleAlly, 0, Effect::Revive { hp_percent: 25 }),
        ),
    ]);
    actions.extend(guardian_actions());
    actions.extend(sky_actions());
    let items = BTreeMap::from([
        (
            ItemId::new("potion"),
            ItemDef {
                action: ActionId::new("potion"),
                rarity: crate::action::Rarity::Common,
                price: 0,
            },
        ),
        (
            ItemId::new("revive-feather"),
            ItemDef {
                action: ActionId::new("revive-feather"),
                rarity: crate::action::Rarity::Common,
                price: 0,
            },
        ),
    ]);

    BattleSetup {
        encounter: Encounter {
            opening: Opening::Normal,
            inventory: BTreeMap::from([(ItemId::new("potion"), 2)]),
            party,
            enemies,
            forms: BTreeMap::from([("skeleton".to_owned(), fighter("skeleton"))]),
        },
        actions,
        items,
    }
}

/// Steps until the gauge of `id` fills and its action joins the queue;
/// returns every event seen.
pub(crate) fn until_queued(battle: &mut Battle, id: CombatantId) -> Vec<BattleEvent> {
    run_until(
        battle,
        |event| matches!(event, BattleEvent::ActionQueued { actor, .. } if *actor == id),
    )
}

/// Steps until an event matches (at most 10 000 ticks); returns every event seen.
pub(crate) fn run_until(
    battle: &mut Battle,
    done: impl Fn(&BattleEvent) -> bool,
) -> Vec<BattleEvent> {
    let mut seen = Vec::new();
    for _ in 0..10_000 {
        let events = battle.step();
        let finished = events.iter().any(&done);
        seen.extend(events);
        if finished {
            return seen;
        }
    }
    panic!("no matching event within 10 000 ticks");
}

/// A defense of `kind`, level 1.
pub(crate) fn attuned(kind: Element) -> Attunement {
    Attunement {
        kind: Some(kind),
        level: ElementLevel::ONE,
    }
}
