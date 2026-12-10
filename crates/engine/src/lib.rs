//! Battle rules of the game: the ATB loop, the action queue, damage, statuses
//! and enemy AI.
//!
//! The engine is deterministic and does no I/O: a [`Battle`] is built from a
//! [`BattleSetup`] and a seed, advanced one tick (100 ms) at a time with
//! [`Battle::step`], and driven by player [`Command`]s (given while a hero's
//! gauge charges, run when it fills). Every change is reported
//! as a [`BattleEvent`]. Given the same setup, seed and commands on the same
//! ticks, the same events come out, on any machine.
//!
//! All arithmetic is integer. Percentages are basis points (10 000 = 100%).
//!
//! # Example
//!
//! ```
//! use std::collections::BTreeMap;
//!
//! use engine::{
//!     ActionCategory, ActionDef, ActionId, Ai, AiAct, AiPhase, AiProfile, AiRule, Attributes, Battle,
//!     BattleSetup, CombatantSetup, Condition, DefenseWeights, Effect, Encounter, Equipment, Opening,
//!     PartyControl, Shape, Size, Stats, TargetPick, TargetRule,
//! };
//!
//! let attack = ActionId::new("attack");
//! let fighter = |name: &str| CombatantSetup {
//!     name: name.to_owned(),
//!     stats: Stats {
//!         level: 10,
//!         max_hp: 300,
//!         max_mp: 10,
//!         attributes: Attributes {
//!             strength: 20,
//!             dexterity: 50,
//!             agility: 50,
//!             vitality: 15,
//!             magic: 10,
//!             spirit: 10,
//!             luck: 10,
//!         },
//!         equipment: Equipment::default(),
//!         defense_weights: DefenseWeights::default(),
//!     },
//!     attack: attack.clone(),
//!     actions: Vec::new(),
//!     element: engine::Attunement::default(),
//!     items: BTreeMap::new(),
//!     immune_to: Vec::new(),
//!     element_boost: BTreeMap::new(),
//!     lines: Vec::new(),
//!     escape_offer: None,
//!     status_immunities: Vec::new(),
//!     size: Size::Medium,
//!     race: None,
//!     rank: engine::MonsterRank::Common,
//!     ranged: false,
//!     skills: BTreeMap::new(),
//!     passives: Vec::new(),
//!     // Enemies are always engine-controlled, so they need an AI.
//!     ai: Some(Ai::Script(AiProfile {
//!         phases: vec![AiPhase {
//!             from_hp_percent: 100,
//!             rules: vec![AiRule {
//!                 when: Condition::Always,
//!                 weight: 1,
//!                 act: AiAct::Attack,
//!                 target: TargetPick::RandomOpponent,
//!             }],
//!         }],
//!     })),
//!     hp: None,
//!     mp: None,
//!     well_rested: None,
//!     guest: false,
//!     leader: false,
//! };
//!
//! let setup = BattleSetup {
//!     encounter: Encounter {
//!         opening: Opening::Normal,
//!         inventory: BTreeMap::new(),
//!         party: vec![fighter("hero")],
//!         enemies: vec![fighter("wolf")],
//!         forms: BTreeMap::new(),
//!     },
//!     actions: BTreeMap::from([(
//!         attack,
//!         ActionDef {
//!             category: ActionCategory::Attack,
//!             target: TargetRule::SingleEnemy,
//!             mp_cost: 0,
//!             mp_per_target: false,
//!             effect: Effect::PhysicalDamage { power: 16, element: None },
//!             also: None,
//!             melee: true,
//!             hits: 1,
//!             secondary: None,
//!             shape: Shape::default(),
//!         },
//!     )]),
//!     items: BTreeMap::new(),
//! };
//!
//! let mut battle = Battle::new(setup, 42, PartyControl::Player).unwrap();
//! let events = battle.step();
//! assert_eq!(battle.tick(), 1);
//! # let _ = events;
//! ```

mod action;
mod ai;
mod atb;
mod battle;
mod combatant;
mod conditions;
mod damage;
#[cfg(feature = "sandbox")]
mod debug;
mod effects;
pub mod element;
mod event;
mod explain;
mod gambit;
mod ids;
mod preview;
mod race;
mod record;
mod rng;
mod setup;
mod size;
mod stats;
mod status;

#[cfg(test)]
mod test_support;

pub use action::{
    ActionCategory, ActionDef, Affinity, Attribute, Boosted, Effect, ItemDef, MenuOrder, Rarity,
    Secondary, Shape, Spread, TargetRule, restore_range,
};
pub use ai::{
    Ai, AiAct, AiPhase, AiProfile, AiRule, AnnouncedIntent, Condition, IntentCommand, IntentTarget,
    TargetPick,
};
pub use atb::{ATB_FULL, TICK_MS};
pub use battle::{
    Battle, Command, CommandError, CommandKind, EscapeWindow, Outcome, PartyControl, SpokenLine,
};
pub use combatant::{Combatant, TurnState};
pub use element::{Attunement, Element, ElementLevel};
pub use event::{BattleEvent, CancelReason, FailReason, StatusEndReason};
pub use explain::{BlowSteps, ExtraHit, explain_against};
pub use gambit::{Gambit, GambitCondition, GambitSubject};
pub use ids::{ActionId, CombatantId, ItemId, Side};
pub use preview::{Preview, TargetPreview};
pub use race::Race;
pub use record::{BattleRecord, PlayerInput, RecordedInput, ReplayError};
pub use rng::Rng;
pub use setup::{
    BattleSetup, CombatantSetup, Encounter, EscapeOffer, FoeLine, LineTrigger, MAX_PER_SIDE,
    MonsterRank, Opening, SetupError,
};
pub use size::{Size, WeaponKind, WeaponSignature, size_percent};
pub use stats::{
    ARMOR_FACTOR, Attributes, DefenseWeights, Equipment, MAX_ATTRIBUTE, MAX_HP, MAX_MP, Stats,
    from_item,
};
pub use status::{Passive, StatusKind, StatusTimer, WELL_RESTED_TICKS};
