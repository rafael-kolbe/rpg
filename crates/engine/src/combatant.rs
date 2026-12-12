//! A combatant's state during a battle.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ai::{Ai, Intent, Wait};
use crate::element::{Attunement, Element};
use crate::ids::{ActionId, CombatantId, ItemId, Side};
use crate::setup::CombatantSetup;
use crate::stats::Stats;
use crate::status::{ActiveStatus, Passive, StatusKind, StatusTimer, WELL_RESTED_TICKS};
use utils::numbers::saturating_u16;

/// What an Attack is made of (`PLAN.md`, Attack): a neutral blow or a
/// technic, a basic attack with an element, or a spell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Strike {
    /// Strength or Dexterity, both, the level and the weapon's Atk.
    Neutral,
    /// The main attribute, Magic, the level and the weapon's M.Atk.
    Elemental,
    /// Magic, Spirit, the level and the weapon's M.Atk.
    Magical,
}

/// Where a combatant is in its turn cycle.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnState {
    /// The ATB gauge is filling (or stopped by Sleep or a knockout). Its
    /// command for the coming turn may already be chosen.
    Charging,
    /// The gauge filled: its command is in the action queue, run on this
    /// tick (or held while the combatant is out of time).
    Queued,
    /// Left the battle (a thief running off with its loot): out of reach,
    /// no more turns, and no reward.
    Fled,
}

/// A combatant in a battle. Read-only outside the engine.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent yes/no traits from content, not states of a machine"
)]
#[derive(Debug, Clone)]
pub struct Combatant {
    pub(crate) id: CombatantId,
    pub(crate) side: Side,
    pub(crate) name: String,
    pub(crate) stats: Stats,
    pub(crate) attack: ActionId,
    pub(crate) actions: Vec<ActionId>,
    /// The element it defends with ([`CombatantSetup::element`]).
    pub(crate) element: Attunement,
    pub(crate) status_immunities: Vec<StatusKind>,
    pub(crate) passives: Vec<Passive>,
    pub(crate) ai: Option<Ai>,
    pub(crate) player_controlled: bool,
    /// Its fall ends the battle for its side ([`CombatantSetup::leader`]).
    pub(crate) leader: bool,
    /// Its own versions of actions ([`CombatantSetup::skills`]).
    pub(crate) skills: BTreeMap<ActionId, crate::action::ActionDef>,
    /// Its body size ([`CombatantSetup::size`]).
    pub(crate) size: crate::size::Size,
    /// What kind of foe it is ([`CombatantSetup::rank`]).
    pub(crate) rank: crate::setup::MonsterRank,
    /// Who called it into the battle (a summon, a raised body): it leaves
    /// no experience and no loot, and falls with its caller.
    pub(crate) summoner: Option<CombatantId>,
    /// Percent slower its gauge fills until it is full again, after an
    /// action that leaves it winded ([`crate::action::Shape::slow_after`]).
    pub(crate) winded: u8,
    /// A guest in the party ([`CombatantSetup::guest`]).
    pub(crate) guest: bool,
    /// What kind of being it is ([`CombatantSetup::race`]).
    pub(crate) race: Option<crate::race::Race>,
    /// Fights from afar ([`CombatantSetup::ranged`]).
    pub(crate) ranged: bool,
    /// Max MP it began the battle with (what an Aegis save takes 40% of).
    pub(crate) initial_max_mp: u16,
    /// Statuses a sturdy boss shrugs off until a tick, after one ended.
    pub(crate) sturdy_until: BTreeMap<StatusKind, u32>,
    /// A sturdy boss resists another Mana Drain until this tick.
    pub(crate) drained_until: u32,

    pub(crate) hp: u32,
    pub(crate) mp: u16,
    /// ATB gauge, `0..=ATB_FULL`.
    pub(crate) atb: u32,
    pub(crate) state: TurnState,
    pub(crate) statuses: Vec<ActiveStatus>,
    /// The command for its next turn, run when the gauge fills: the AI's
    /// choice, or the player's order (whose item is already reserved).
    pub(crate) intent: Option<Intent>,
    /// Items it stole: it flees with them on its next turn, or drops them
    /// when knocked out first.
    pub(crate) stolen: Vec<ItemId>,
    /// Knocked out by an ally's Devour rather than by the other side.
    pub(crate) devoured: bool,
    /// Waits of its script's once-every-few-actions rules, by action.
    pub(crate) waits: BTreeMap<ActionId, Wait>,
    /// The actions of its script's opening rules whose chance came up.
    pub(crate) opens_with: BTreeSet<ActionId>,
    /// Its lines not said yet ([`CombatantSetup::lines`]).
    pub(crate) lines: Vec<crate::setup::FoeLine>,
    /// Its escape offer, until made ([`CombatantSetup::escape_offer`]).
    pub(crate) escape_offer: Option<crate::setup::EscapeOffer>,
    /// Action categories that cannot hurt it ([`CombatantSetup::immune_to`]).
    pub(crate) immune_to: Vec<crate::action::ActionCategory>,
    /// Extra damage by element, in percent ([`CombatantSetup::element_boost`]).
    pub(crate) element_boost: BTreeMap<Element, u8>,
    /// Its own items ([`CombatantSetup::items`]), for a monster or a guest;
    /// `None` for the party's own heroes, who draw on the party's bag.
    pub(crate) items: Option<BTreeMap<ItemId, u16>>,
    /// Gravity damage taken, weighted by level: every
    /// [`crate::damage::GRAVITY_UNIT`] of it takes a point of Agility.
    pub(crate) gravity_taken: u64,
    /// Death damage taken, weighted by level: every
    /// [`crate::damage::DEATH_UNIT`] of it takes a point of MP and max MP.
    pub(crate) death_taken: u64,
    /// How many times it used each action in this battle.
    pub(crate) used: BTreeMap<ActionId, u8>,
    /// Own actions taken without each status its script watches
    /// ([`crate::ai::Condition::LacksStatusFor`]).
    pub(crate) without: BTreeMap<StatusKind, u8>,
}

impl Combatant {
    pub(crate) fn new(
        id: CombatantId,
        side: Side,
        setup: CombatantSetup,
        player_controlled: bool,
    ) -> Self {
        let status_immunities = setup.all_status_immunities();
        Self {
            id,
            side,
            hp: setup.hp.unwrap_or(setup.stats.max_hp),
            mp: setup.mp.unwrap_or(setup.stats.max_mp),
            name: setup.name,
            stats: setup.stats,
            attack: setup.attack,
            actions: setup.actions,
            element: setup.element,
            status_immunities,
            passives: setup.passives,
            ai: setup.ai,
            leader: setup.leader,
            skills: setup.skills,
            size: setup.size,
            rank: setup.rank,
            summoner: None,
            winded: 0,
            guest: setup.guest,
            race: setup.race,
            ranged: setup.ranged,
            initial_max_mp: setup.stats.max_mp,
            sturdy_until: BTreeMap::new(),
            drained_until: 0,
            player_controlled,
            atb: 0,
            state: TurnState::Charging,
            statuses: setup
                .well_rested
                .filter(|&ticks| ticks > 0)
                .map(|ticks| {
                    let mut rested =
                        ActiveStatus::new(StatusKind::WellRested, Some(WELL_RESTED_TICKS));
                    if let Some(timer) = &mut rested.timer {
                        timer.remaining_ticks = ticks.min(WELL_RESTED_TICKS);
                    }
                    rested
                })
                .into_iter()
                .collect(),
            intent: None,
            stolen: Vec::new(),
            devoured: false,
            waits: BTreeMap::new(),
            opens_with: BTreeSet::new(),
            lines: setup.lines,
            escape_offer: setup.escape_offer,
            immune_to: setup.immune_to,
            element_boost: setup.element_boost,
            items: (side == Side::Enemies || setup.guest).then_some(setup.items),
            used: BTreeMap::new(),
            gravity_taken: 0,
            death_taken: 0,
            without: BTreeMap::new(),
        }
    }

    /// Position in the battle.
    #[must_use]
    pub fn id(&self) -> CombatantId {
        self.id
    }

    /// The Attack behind its blow, the same for heroes and monsters (a
    /// monster's natural weapon is its claws, fangs or focus):
    /// [`Stats::attack`], [`Stats::elemental_attack`] or
    /// [`Stats::magic_attack`].
    pub(crate) fn blow_attack(&self, strike: Strike, melee: bool) -> u32 {
        match strike {
            Strike::Neutral => self.stats.attack(melee),
            Strike::Elemental => self.stats.elemental_attack(melee),
            Strike::Magical => self.stats.magic_attack(),
        }
    }

    /// Whether its basic attack strikes with an element: an Element
    /// Aura's, the weapon's (or ammunition's), or Holy under a Sacred Weapon.
    pub(crate) fn attacks_with_an_element(&self) -> bool {
        self.stats.equipment.element.is_some()
            || self.has_status(StatusKind::SacredWeapon)
            || self.has_status(StatusKind::ElementAura)
    }

    /// Side it fights on.
    #[must_use]
    pub fn side(&self) -> Side {
        self.side
    }

    /// Fluent message id of its display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The element it defends with, and that element's level: an Element
    /// Aura's while it lasts, at the level it had.
    #[must_use]
    pub fn attunement(&self) -> Attunement {
        match self
            .status(StatusKind::ElementAura)
            .and_then(|aura| aura.element)
        {
            Some(kind) => Attunement {
                kind: Some(kind),
                ..self.element
            },
            None => self.element,
        }
    }

    /// What kind of foe it is.
    #[must_use]
    pub fn rank(&self) -> crate::setup::MonsterRank {
        self.rank
    }

    /// Called into the battle by another: it leaves no experience and no
    /// loot.
    #[must_use]
    pub fn summoned(&self) -> bool {
        self.summoner.is_some()
    }

    /// How big it is.
    #[must_use]
    pub fn size(&self) -> crate::size::Size {
        self.size
    }

    /// Level, max HP/MP, attributes and equipment.
    #[must_use]
    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// The action its Attack command performs.
    #[must_use]
    pub fn attack_action(&self) -> &ActionId {
        &self.attack
    }

    /// Spells and abilities it knows.
    #[must_use]
    pub fn known_actions(&self) -> &[ActionId] {
        &self.actions
    }

    /// Current HP.
    #[must_use]
    pub fn hp(&self) -> u32 {
        self.hp
    }

    /// Current MP.
    #[must_use]
    pub fn mp(&self) -> u16 {
        self.mp
    }

    /// ATB gauge, `0..=`[`ATB_FULL`](crate::ATB_FULL).
    #[must_use]
    pub fn atb(&self) -> u32 {
        self.atb
    }

    /// Where it is in its turn cycle.
    #[must_use]
    pub fn state(&self) -> TurnState {
        self.state
    }

    /// Techniques it always has.
    #[must_use]
    pub fn passives(&self) -> &[Passive] {
        &self.passives
    }

    /// The base chance a physical hit is guarded, when it can be: the Guard
    /// passive's or the Guard status's, and awake to raise the guard.
    pub(crate) fn guard_base(&self) -> Option<u8> {
        if self.has_status(StatusKind::Sleep)
            || self.has_status(StatusKind::Distracted)
            || self.has_status(StatusKind::Stun)
            || self.has_status(StatusKind::Freeze)
        {
            return None;
        }
        let passive = self.passives.iter().find_map(|p| match p {
            Passive::Guard { percent } => Some(*percent),
            _ => None,
        });
        passive.or_else(|| {
            self.has_status(StatusKind::Guard)
                .then_some(crate::status::GUARD_PERCENT)
        })
    }

    /// The status of `kind` on it, if any.
    pub(crate) fn status(&self, kind: StatusKind) -> Option<&ActiveStatus> {
        self.statuses.iter().find(|status| status.kind == kind)
    }

    /// The potency of its `kind` status, 0 without it.
    pub(crate) fn potency(&self, kind: StatusKind) -> u16 {
        self.status(kind).map_or(0, |status| status.potency)
    }

    /// What its passives of one sort add up to.
    pub(crate) fn passive_sum(&self, of: impl Fn(&Passive) -> Option<u8>) -> u16 {
        self.passives.iter().filter_map(of).map(u16::from).sum()
    }

    /// Statuses currently on it, with the time left on timed ones.
    pub fn statuses(&self) -> impl Iterator<Item = (StatusKind, Option<StatusTimer>)> + '_ {
        self.statuses
            .iter()
            .map(|status| (status.kind, status.timer))
    }

    /// The charges left on a status that counts them (a Sacred Veil, an
    /// Impetus, an Elemental Barrier), or the stacks of one that piles up
    /// (Break, Frenzy); `None` for the others.
    #[must_use]
    pub fn charges(&self, kind: StatusKind) -> Option<u16> {
        let status = self.status(kind)?;
        match kind {
            StatusKind::SacredVeil | StatusKind::Impetus | StatusKind::ElementalBarrier => {
                Some(status.potency)
            }
            StatusKind::Break | StatusKind::Frenzy => Some(u16::from(status.stacks)),
            _ => None,
        }
    }

    /// Whether its gauge fills at Haste speed now: under a Haste, or while
    /// an Impetus charge runs.
    pub(crate) fn hasted(&self) -> bool {
        self.has_status(StatusKind::Haste)
            || self
                .status(StatusKind::Impetus)
                .is_some_and(|impetus| impetus.counting)
    }

    /// Whether it has the given status.
    #[must_use]
    pub fn has_status(&self, kind: StatusKind) -> bool {
        self.statuses.iter().any(|status| status.kind == kind)
    }

    /// Ticks left of a night at the inn; none once it ended.
    #[must_use]
    pub fn well_rested(&self) -> Option<u16> {
        self.status(StatusKind::WellRested)
            .and_then(|status| status.timer)
            .map(|timer| timer.remaining_ticks)
    }

    /// Whether it is knocked out (0 HP).
    #[must_use]
    pub fn is_knocked_out(&self) -> bool {
        self.hp == 0
    }

    /// Whether it fled the battle.
    #[must_use]
    pub fn has_fled(&self) -> bool {
        self.state == TurnState::Fled
    }

    /// Whether it is no longer in the fight: knocked out or fled.
    #[must_use]
    pub fn is_out(&self) -> bool {
        self.hp == 0 || self.has_fled()
    }

    /// Whether the player chooses its commands.
    #[must_use]
    pub fn is_player_controlled(&self) -> bool {
        self.player_controlled
    }

    /// Current HP as a percentage of max HP, rounded up so that a living
    /// combatant is never at 0%.
    pub(crate) fn hp_percent(&self) -> u16 {
        let percent = u64::from(self.hp) * 100;
        saturating_u16(percent.div_ceil(u64::from(self.stats.max_hp)))
    }

    /// Back to an empty gauge after acting, cancelling or falling asleep.
    pub(crate) fn reset_turn(&mut self) {
        self.atb = 0;
        self.state = TurnState::Charging;
        if let Some(impetus) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::Impetus)
        {
            impetus.counting = true;
        }
    }

    pub(crate) fn remove_status(&mut self, kind: StatusKind) -> bool {
        let before = self.statuses.len();
        self.statuses.retain(|status| status.kind != kind);
        self.statuses.len() != before
    }
}
