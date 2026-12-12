//! Everything that happens in a battle, as reported to the outside.

use serde::Serialize;

use crate::action::Affinity;
use crate::battle::Outcome;
use crate::element::Element;
use crate::ids::{ActionId, CombatantId, ItemId};
use crate::status::StatusKind;

/// One change in a battle. The client animates these; it never recomputes
/// rules from them.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum BattleEvent {
    /// The player chose a hero's command for its coming turn; it runs when
    /// the gauge fills. An item is reserved at once.
    CommandChosen {
        /// Who.
        actor: CombatantId,
        /// The action that will run.
        action: ActionId,
        /// The item it will use, already taken from the inventory.
        item: Option<ItemId>,
    },
    /// A gauge filled and its command joined the action queue.
    ActionQueued {
        /// Who.
        actor: CombatantId,
        /// The action that will run.
        action: ActionId,
        /// The item being used, already taken from the inventory.
        item: Option<ItemId>,
    },
    /// A queued action ran: its effects follow.
    ActionStarted {
        /// Who.
        actor: CombatantId,
        /// The action.
        action: ActionId,
        /// The item used, if any.
        item: Option<ItemId>,
        /// Final targets, after retargeting.
        targets: Vec<CombatantId>,
        /// MP spent.
        mp_spent: u16,
    },
    /// A chosen or queued action was dropped before executing. A reserved
    /// item went back to the inventory.
    ActionCancelled {
        /// Who.
        actor: CombatantId,
        /// The action.
        action: ActionId,
        /// The item returned to the inventory, if any.
        item: Option<ItemId>,
        /// Why.
        reason: CancelReason,
    },
    /// A queued action could not run when its turn came; the
    /// turn is spent. A reserved item went back to the inventory.
    ActionFailed {
        /// Who.
        actor: CombatantId,
        /// The action.
        action: ActionId,
        /// The item returned to the inventory, if any.
        item: Option<ItemId>,
        /// Why.
        reason: FailReason,
    },
    /// Damage from an action.
    Damaged {
        /// Who took it.
        target: CombatantId,
        /// HP lost (0 when an elemental immunity cancels it, shown as "0").
        amount: u32,
        /// Whether it was a critical hit.
        critical: bool,
        /// Whether the 150% Distracted multiplier applied.
        distracted: bool,
        /// Whether the target guarded the hit (Guard), halving it.
        guarded: bool,
        /// Elemental affinity that changed the damage, if any.
        affinity: Option<Affinity>,
        /// The element it struck with (an action's own, a weapon's, an
        /// arrow's); `None` for a plain blow.
        element: Option<Element>,
    },
    /// HP restored by an action.
    Healed {
        /// Who.
        target: CombatantId,
        /// HP actually restored (capped at max HP).
        amount: u32,
    },
    /// MP taken by a Mana Drain.
    MpDrained {
        /// From whom.
        target: CombatantId,
        /// MP taken.
        amount: u16,
    },
    /// MP restored by an action.
    MpRestored {
        /// Who.
        target: CombatantId,
        /// MP actually restored (capped at max MP).
        amount: u16,
    },
    /// A knocked-out combatant came back.
    Revived {
        /// Who.
        target: CombatantId,
        /// HP after revival.
        hp: u32,
    },
    /// The party may run from the battle for `seconds` ([`crate::Battle::escape`]).
    EscapeOffered {
        /// Fluent message id of what is said.
        message: String,
        /// How long the offer stays open.
        seconds: u16,
    },
    /// A Gravity blow took Agility, for the rest of the battle.
    AgilityLost {
        /// Who lost it.
        target: CombatantId,
        /// Points lost.
        amount: u16,
    },
    /// A Death blow took MP and max MP, for the rest of the battle.
    MaxMpLost {
        /// Who lost it.
        target: CombatantId,
        /// Points lost (of both).
        amount: u16,
    },
    /// The escape offer closed unused: the party stayed, or its time ran
    /// out.
    EscapeClosed,
    /// Someone says a line in battle ([`crate::setup::FoeLine`]).
    LineSaid {
        /// Who says it.
        speaker: CombatantId,
        /// Fluent message id of the line.
        message: String,
    },
    /// A creature called by `actor` joined the battle at full HP, in the
    /// place of a fallen ally or in a new one.
    Summoned {
        /// Who called it.
        actor: CombatantId,
        /// The creature, standing where it now fights.
        combatant: CombatantId,
    },
    /// Poison pulse.
    PoisonDamaged {
        /// Who.
        target: CombatantId,
        /// HP lost.
        amount: u32,
    },
    /// Burn pulse: Fire damage, through the elemental table and a Magic
    /// Barrier.
    BurnDamaged {
        /// Who.
        target: CombatantId,
        /// HP lost (0 when its element is immune to Fire).
        amount: u32,
        /// Elemental affinity that changed the damage, if any.
        affinity: Option<Affinity>,
    },
    /// Regen pulse.
    Regenerated {
        /// Who.
        target: CombatantId,
        /// HP restored.
        amount: u32,
    },
    /// A status took hold (or was refreshed).
    StatusApplied {
        /// Who.
        target: CombatantId,
        /// The status.
        status: StatusKind,
    },
    /// A physical attack did not land (shown as "Miss").
    Missed {
        /// Who was aimed at.
        target: CombatantId,
    },
    /// A blow or a spell that landed was dodged anyway, by Luck (shown as
    /// "Perfect dodge").
    Dodged {
        /// Who dodged it.
        target: CombatantId,
    },
    /// An Elemental Barrier took an elemental blow aimed at the target: it
    /// dealt and brought nothing.
    ElementBlocked {
        /// Who the blow was aimed at.
        target: CombatantId,
        /// The blow's element.
        element: Element,
    },
    /// A hostile status failed against the target's Luck (shown as "Resist").
    StatusResisted {
        /// Who was aimed at.
        target: CombatantId,
        /// The status.
        status: StatusKind,
    },
    /// A status did not take hold: the target is immune (shown as "Immune").
    StatusImmune {
        /// Who.
        target: CombatantId,
        /// The status.
        status: StatusKind,
    },
    /// A status ended.
    StatusRemoved {
        /// Who.
        target: CombatantId,
        /// The status.
        status: StatusKind,
        /// Why it ended.
        reason: StatusEndReason,
    },
    /// A combatant with Cover took a single-target attack meant for an ally.
    Covered {
        /// Who took the attack.
        protector: CombatantId,
        /// Who was aimed at.
        protected: CombatantId,
    },
    /// A spell echoed (its critical): it lands again, at half strength, on
    /// these targets.
    Echoed {
        /// The caster.
        actor: CombatantId,
        /// Where the echo lands, in order.
        targets: Vec<CombatantId>,
    },
    /// A thief took an item from the party's bag.
    Stole {
        /// The thief.
        actor: CombatantId,
        /// Who it was taken from.
        target: CombatantId,
        /// The item.
        item: ItemId,
    },
    /// A thief ran off with what it stole.
    Fled {
        /// Who.
        combatant: CombatantId,
    },
    /// A thief knocked out before fleeing dropped what it stole.
    Recovered {
        /// The thief.
        combatant: CombatantId,
        /// The item, back in the bag.
        item: ItemId,
    },
    /// A piece of gear (or a passive) set off an action, free of MP: a
    /// blade that bursts into flame on a hit, armor that answers a blow.
    /// What it does follows as its own events.
    SetOff {
        /// Whose gear.
        actor: CombatantId,
        /// The action.
        action: ActionId,
        /// Where it goes.
        target: CombatantId,
    },
    /// HP reached 0. Statuses are cleared and queued actions cancelled.
    KnockedOut {
        /// Who.
        combatant: CombatantId,
    },
    /// One side is out of combatants.
    BattleEnded {
        /// Who won.
        outcome: Outcome,
    },
}

/// Why a queued action was dropped.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CancelReason {
    /// The actor was knocked out.
    ActorKnockedOut,
    /// The actor fell asleep.
    ActorAsleep,
    /// The player took the command back before the gauge filled; the gauge
    /// starts over.
    Withdrawn,
}

/// Why a queued action could not run.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailReason {
    /// MP dropped below the cost while the action waited.
    NotEnoughMp,
    /// The actor was silenced while a spell waited.
    Silenced,
    /// The actor was exhausted while a technic waited.
    Exhausted,
    /// No valid target was left on the targeted side.
    NoValidTarget,
    /// Paralysis made it fail.
    Paralyzed,
}

/// Why a status ended.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusEndReason {
    /// Its duration ran out.
    Expired,
    /// An item or spell removed it.
    Cured,
    /// Replaced by its opposite (Haste ↔ Slow).
    Replaced,
    /// A hit ended it (Distracted, Sleep).
    Hit,
    /// The combatant's own gauge filled (Distracted).
    GaugeFull,
    /// A foe's action took it off (a buff).
    Dispelled,
    /// It did its work and is gone (an Aegis that spared a killing blow).
    Spent,
}
