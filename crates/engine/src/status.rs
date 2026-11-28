//! Status conditions and their timers.

use serde::{Deserialize, Serialize};

/// Ticks between two Poison or Regen pulses (3 s).
pub(crate) const PULSE_INTERVAL_TICKS: u16 = 30;
/// Share of max HP lost to Poison, or restored by Regen, per pulse.
pub(crate) const PULSE_PERCENT: u16 = 5;
/// Chance that Cover takes a single-target attack meant for an ally, in
/// percent.
pub(crate) const COVER_PERCENT: u8 = 70;
/// Chance that Guard halves a physical hit, in percent, before Luck adds
/// one point per 10 ([`crate::damage::guard_chance`]).
pub(crate) const GUARD_PERCENT: u8 = 15;

/// A status condition.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    /// Loses 5% of max HP every 3 s.
    Poison,
    /// Recovers 5% of max HP every 3 s.
    Regen,
    /// ATB gauge stops until the combatant takes damage or the status ends.
    Sleep,
    /// Cannot use Magic.
    Silence,
    /// Cannot use Technics.
    Exhaust,
    /// ATB gauge fills twice as fast. Replaces Slow.
    Haste,
    /// ATB gauge fills at half speed. Replaces Haste.
    Slow,
    /// Physical damage taken is halved.
    Barrier,
    /// Magical damage taken is halved.
    MagicBarrier,
    /// Turned away: the next hit taken deals 150%. Ends on that hit or when
    /// the combatant's own ATB gauge fills.
    Distracted,
    /// Guards the allies: a single-target attack on one of them has a 70%
    /// chance to hit this combatant instead.
    Cover,
    /// On guard: a physical hit has a chance (15%, more with Luck) to be
    /// halved. The status form of the [`Passive::Guard`] technique.
    Guard,
    /// The ATB gauge empties when it takes hold and fills 25% slower (on top
    /// of Slow); each action has a 70% chance to fail, 0.2% less per point
    /// of Vitality.
    Paralyze,
    /// Magical damage it deals is 30% higher.
    Focus,
    /// In the air: close-range actions ([`crate::ActionDef::melee`]) cannot
    /// reach it.
    Flight,
    /// Out of time (Gravity took all its Agility): its gauge stands still
    /// and its queued action never comes; it can still be hurt and healed.
    /// Lasts the whole battle, through a knockout.
    Timeless,
    /// Its spirit is spent (Death took all its max MP): knocked out, and no
    /// revival brings it back in this battle.
    Death,
    /// Its attributes, element and immunities are known to
    /// the other side. Lasts the whole battle, through a knockout and a revival; a
    /// creature raised into another form loses it.
    Analyzed,
}

impl StatusKind {
    /// Every status, in the order the wiki lists them.
    pub const ALL: [Self; 18] = [
        Self::Poison,
        Self::Regen,
        Self::Sleep,
        Self::Silence,
        Self::Exhaust,
        Self::Haste,
        Self::Slow,
        Self::Barrier,
        Self::MagicBarrier,
        Self::Distracted,
        Self::Cover,
        Self::Guard,
        Self::Paralyze,
        Self::Focus,
        Self::Flight,
        Self::Timeless,
        Self::Death,
        Self::Analyzed,
    ];

    /// Whether the status hurts whoever has it (shown with its time left).
    #[must_use]
    pub fn is_harmful(self) -> bool {
        match self {
            Self::Poison
            | Self::Sleep
            | Self::Silence
            | Self::Exhaust
            | Self::Slow
            | Self::Distracted
            | Self::Paralyze
            | Self::Timeless
            | Self::Death => true,
            Self::Regen
            | Self::Haste
            | Self::Barrier
            | Self::MagicBarrier
            | Self::Cover
            | Self::Guard
            | Self::Flight
            | Self::Focus
            | Self::Analyzed => false,
        }
    }

    /// Whether the status must be given a duration when applied.
    #[must_use]
    pub fn needs_duration(self) -> bool {
        !matches!(self, Self::Distracted | Self::Analyzed)
    }
}

/// A technique a combatant always has, not an action it uses.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Passive {
    /// A physical hit has a chance (15%, more with Luck) to be halved.
    Guard,
}

/// Time left on a timed status.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusTimer {
    /// Ticks until it ends.
    pub remaining_ticks: u16,
    /// Ticks it lasted when applied (or last refreshed).
    pub duration_ticks: u16,
}

/// A status currently on a combatant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActiveStatus {
    pub(crate) kind: StatusKind,
    /// `None` for statuses that end on an event rather than a timer.
    pub(crate) timer: Option<StatusTimer>,
    /// Ticks since the last Poison/Regen pulse.
    pub(crate) pulse_ticks: u16,
}

impl ActiveStatus {
    pub(crate) fn new(kind: StatusKind, duration_ticks: Option<u16>) -> Self {
        Self {
            kind,
            timer: duration_ticks.map(|ticks| StatusTimer {
                remaining_ticks: ticks,
                duration_ticks: ticks,
            }),
            pulse_ticks: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StatusKind;

    #[test]
    fn all_lists_every_status_once() {
        // A new status fails to compile here until it joins `ALL`.
        let position = |kind: StatusKind| match kind {
            StatusKind::Poison => 0,
            StatusKind::Regen => 1,
            StatusKind::Sleep => 2,
            StatusKind::Silence => 3,
            StatusKind::Exhaust => 4,
            StatusKind::Haste => 5,
            StatusKind::Slow => 6,
            StatusKind::Barrier => 7,
            StatusKind::MagicBarrier => 8,
            StatusKind::Distracted => 9,
            StatusKind::Cover => 10,
            StatusKind::Guard => 11,
            StatusKind::Paralyze => 12,
            StatusKind::Focus => 13,
            StatusKind::Flight => 14,
            StatusKind::Timeless => 15,
            StatusKind::Death => 16,
            StatusKind::Analyzed => 17,
        };
        for (index, kind) in StatusKind::ALL.into_iter().enumerate() {
            assert_eq!(position(kind), index);
        }
    }
}
