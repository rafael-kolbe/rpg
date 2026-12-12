//! Status conditions and their timers.

use serde::{Deserialize, Serialize};

/// Ticks between two Regen, Serenity, Bleeding or Burn pulses (3 s).
pub(crate) const PULSE_INTERVAL_TICKS: u16 = 30;
/// Ticks between two Poison pulses (2 s): little, often, for long.
pub(crate) const POISON_INTERVAL_TICKS: u16 = 20;
/// Share of max HP restored by Regen per pulse.
pub(crate) const PULSE_PERCENT: u16 = 5;
/// A Poison pulse's base, before the poisoner's level and Magic.
pub(crate) const POISON_BASE: u16 = 5;
/// A Burn pulse's base, before the burner's level and Magic.
pub(crate) const BURN_BASE: u32 = 200;
/// Chance that Cover takes a single-target attack meant for an ally, in
/// percent.
pub(crate) const COVER_PERCENT: u8 = 70;
/// Chance that the Guard status halves a physical hit, in percent; a Guard
/// passive brings its own.
pub(crate) const GUARD_PERCENT: u8 = 15;

/// A status condition.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    /// Every 2 s, `5 + Level / 2 + 3 × Magic` of whoever gave it: no
    /// element, no defense. Little, often, for long (a Burn is the opposite).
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
    /// Charges (potency, 1 to 4), each one gauge fill at Haste speed. A
    /// charge starts only on an empty gauge, so none goes to a gauge already
    /// half full; no timer, the last one spent ends it.
    Impetus,
    /// Physical damage taken is halved.
    Barrier,
    /// Magical damage taken is halved.
    MagicBarrier,
    /// A night at the inn: the gauge fills 50% faster (a Haste wins over
    /// it). It goes from battle to battle; its time runs only in
    /// battle.
    WellRested,
    /// Turned away: the next hit taken deals 150%. Ends on that hit or when
    /// the combatant's own ATB gauge fills.
    Distracted,
    /// Guards the allies: a single-target attack on one of them has a 70%
    /// chance to hit this combatant instead.
    Cover,
    /// On guard: a physical hit has a chance (15%) to be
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
    /// Stunned: the ATB gauge empties and stands still until it ends (a hit does not wake it).
    Stun,
    /// Provoked: its attacks and technics go only at whoever provoked it (whoever placed it), past any Cover.
    Provoked,
    /// Armor broken: Defense 6% lower for each stack, up to 5, until the battle ends.
    Break,
    /// Bleeding: every 2 s, `5 + Level / 2 + 3 × (Strength + Dexterity) / 2` of whoever cut it (Poison's pulse, by the body instead of Magic), and healing it receives is halved.
    Bleeding,
    /// Diseased: its Luck no longer resists statuses, and a status it is immune to still takes hold, for a share of the time (its potency). It passes to a nearby ally when it falls.
    Disease,
    /// Blinded: its attacks and technics lose 50 points of accuracy. Spells are not hindered.
    Blind,
    /// Burning: every 3 s, Fire damage of `200 + 2 × Level + 3 × Magic` of whoever lit it, at its action's strength (percent) and raised by Combustion and Fire boosts (softened by Magic Defense; the elemental table and a Magic Barrier count), and Magic Defense 20% lower.
    Burn,
    /// Frozen: the gauge stands still; the next blow taken deals triple damage and breaks the ice.
    Freeze,
    /// Electrified: every blow taken sends a Lightning strike, by the Magic of whoever electrified it, at another of its side, at random.
    Electrified,
    /// Shadow-bound: damage dealt to it reaches every other bound combatant at a share (its potency), 10% less for each later blow of the same action.
    ShadowBind,
    /// Weakened: physical damage it deals is 20% lower.
    Weakened,
    /// Redeemed: damage it takes goes to the Paladin who redeemed it (whoever placed it), softened by its potency in percent.
    Redemption,
    /// A share of the damage aimed at it (its potency, percent) goes back to the attacker as Neutral damage.
    ReflectShield,
    /// Spares it a killing blow once: it stays at 1 HP, the rest of that action deals 0, and its max MP drops by 40% of what it began with. Drains MP; never ends on its own.
    Aegis,
    /// Vitality and Spirit raised by its potency in points (past 255 if need be), with everything they give.
    Blessing,
    /// Magic raised by its potency in points.
    MindElevation,
    /// Defense and Magic Defense its potency in percent higher.
    Fortress,
    /// Critical chance and accuracy raised by its potency.
    EagleEye,
    /// The ATB gauge fills its potency in percent faster.
    QuickReload,
    /// Damage it deals its potency in percent higher.
    SteadyAim,
    /// Evasion raised by its potency in points.
    LightStep,
    /// Foes pick it at its potency in percent of the usual chance (never below 20%).
    Camouflage,
    /// Physical damage it deals its potency in percent higher.
    BattleCry,
    /// Its plain blows become Holy, its potency in percent stronger.
    SacredWeapon,
    /// Damage it takes its potency in percent lower; drains MP while it lasts.
    ArcaneBarrier,
    /// No hostile status takes hold, and damage it takes is its potency in percent lower.
    UnbreakableOath,
    /// Marked: blows of the element it names hit it its potency in percent harder, from anyone.
    ElementalSeal,
    /// Charges (its potency) that each stop the next hostile status outright;
    /// no timer, it ends with the last charge.
    SacredVeil,
    /// Takes on the element it names: defends with it, its plain blows strike with it, and spells of that element and its tier 2 kin deal its potency in percent more.
    ElementAura,
    /// Recovers its potency in percent of max MP every 3 s.
    Serenity,
    /// Studied: damage from anyone hits it its potency in percent harder.
    Studied,
    /// Marked as prey: damage from afar hits it its potency in percent harder.
    Marked,
    /// Defense and Magic Defense its potency in percent higher, and hostile statuses take hold that much less often.
    Steadfast,
    /// Frenzied by the fall of its allies: physical damage it deals its
    /// potency in percent higher for each stack (up to 10). Never ends on
    /// its own.
    Frenzy,
    /// Charges (its potency) that each stop one elemental blow aimed at
    /// anyone of its side: the blow deals nothing and brings nothing.
    /// Neutral blows and True Damage pass. No timer; it ends with the last
    /// charge.
    ElementalBarrier,
}

impl StatusKind {
    /// Every status, in the order the wiki lists them.
    pub const ALL: [Self; 55] = [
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
        Self::Stun,
        Self::Provoked,
        Self::Break,
        Self::Bleeding,
        Self::Disease,
        Self::Blind,
        Self::Burn,
        Self::Freeze,
        Self::Electrified,
        Self::ShadowBind,
        Self::Weakened,
        Self::Redemption,
        Self::ReflectShield,
        Self::Aegis,
        Self::Blessing,
        Self::MindElevation,
        Self::Fortress,
        Self::EagleEye,
        Self::QuickReload,
        Self::SteadyAim,
        Self::LightStep,
        Self::Camouflage,
        Self::BattleCry,
        Self::SacredWeapon,
        Self::ArcaneBarrier,
        Self::UnbreakableOath,
        Self::ElementalSeal,
        Self::SacredVeil,
        Self::ElementAura,
        Self::Serenity,
        Self::Studied,
        Self::Marked,
        Self::Steadfast,
        Self::Impetus,
        Self::WellRested,
        Self::Frenzy,
        Self::ElementalBarrier,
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
            | Self::Death
            | Self::Stun
            | Self::Provoked
            | Self::Break
            | Self::Bleeding
            | Self::Disease
            | Self::Blind
            | Self::Burn
            | Self::Freeze
            | Self::Electrified
            | Self::ShadowBind
            | Self::Weakened
            | Self::ElementalSeal
            | Self::Studied
            | Self::Marked => true,
            Self::Regen
            | Self::Haste
            | Self::WellRested
            | Self::Impetus
            | Self::Barrier
            | Self::MagicBarrier
            | Self::Cover
            | Self::Guard
            | Self::Flight
            | Self::Focus
            | Self::Analyzed
            | Self::Redemption
            | Self::ReflectShield
            | Self::Aegis
            | Self::Blessing
            | Self::MindElevation
            | Self::Fortress
            | Self::EagleEye
            | Self::QuickReload
            | Self::SteadyAim
            | Self::LightStep
            | Self::Camouflage
            | Self::BattleCry
            | Self::SacredWeapon
            | Self::ArcaneBarrier
            | Self::UnbreakableOath
            | Self::SacredVeil
            | Self::ElementAura
            | Self::Serenity
            | Self::Steadfast
            | Self::Frenzy
            | Self::ElementalBarrier => false,
        }
    }

    /// Whether the status must be given a duration when applied.
    #[must_use]
    pub fn needs_duration(self) -> bool {
        !matches!(
            self,
            Self::Distracted
                | Self::Analyzed
                | Self::Break
                | Self::Aegis
                | Self::SacredVeil
                | Self::Impetus
                | Self::Frenzy
                | Self::ElementalBarrier
        )
    }
}

/// A technique a combatant always has, not an action it uses: what the
/// passive skills of the Mastery Tree become in battle. The ones that only
/// change a number for good (max HP, a weapon mastery) are folded into the
/// stats before the battle; these act on the moment.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Passive {
    /// A physical hit has a chance (`percent`, more with Luck) to be halved.
    Guard {
        /// Base chance.
        percent: u8,
    },
    /// The weapon's size penalty shrinks by `points` (75% becomes 75% +
    /// points, never past 100%).
    SizeReading {
        /// Points.
        points: u8,
    },
    /// After a physical hit taken, a chance to strike back with the attack.
    Counterattack {
        /// Chance.
        percent: u8,
    },
    /// Defense and Magic Defense raised by a share (Iron Skin, Shield
    /// Mastery with a shield).
    Toughness {
        /// Defense, percent.
        defense: u8,
        /// Magic Defense, percent.
        magic_defense: u8,
    },
    /// Damage of `element` taken is lower.
    ElementWard {
        /// The element.
        element: crate::element::Element,
        /// Percent.
        percent: u8,
    },
    /// Its statuses take hold more often.
    StatusChance {
        /// Percent added to the chance.
        percent: u8,
    },
    /// Hostile statuses take hold less often on it.
    StatusResist {
        /// Percent taken off the chance.
        percent: u8,
    },
    /// More damage on a foe with a hostile status.
    DamageVsAfflicted {
        /// Percent.
        percent: u8,
    },
    /// More damage on a foe of an element.
    DamageVsElement {
        /// The element.
        element: crate::element::Element,
        /// Percent.
        percent: u8,
    },
    /// More healing received.
    HealReceived {
        /// Percent.
        percent: u8,
    },
    /// While it stands, its allies take less damage.
    ProtectiveAura {
        /// Percent.
        percent: u8,
    },
    /// Below half its HP, Defense and Magic Defense raised.
    Martyrdom {
        /// Percent.
        percent: u8,
    },
    /// Its spells echo more often.
    EchoChance {
        /// Percent added.
        percent: u8,
    },
    /// A status it causes works harder (a burn burns more, a frozen foe
    /// breaks harder).
    StatusBoost {
        /// The status.
        status: StatusKind,
        /// Percent.
        percent: u8,
    },
    /// More damage on a foe of a race.
    DamageVsRace {
        /// The race.
        race: crate::race::Race,
        /// Percent.
        percent: u8,
    },
    /// More damage on a foe of a size.
    DamageVsSize {
        /// The size.
        size: crate::size::Size,
        /// Percent.
        percent: u8,
    },
    /// More damage on a boss (a sturdy foe).
    DamageVsBoss {
        /// Percent.
        percent: u8,
    },
    /// Damage taken from a foe of a race is lower.
    RaceWard {
        /// The race.
        race: crate::race::Race,
        /// Percent.
        percent: u8,
    },
    /// Physical damage taken from afar (arrows, bolts, darts) is lower.
    RangedWard {
        /// Percent.
        percent: u8,
    },
    /// A landed basic attack has a chance to set off an action on its
    /// target, free of MP (a blade that bursts into flame).
    AutoCast {
        /// The action.
        action: crate::ids::ActionId,
        /// Chance.
        percent: u8,
    },
    /// A physical hit taken has a chance to set off an action, free of MP:
    /// a hostile one on the striker, a friendly one on itself.
    CastWhenHit {
        /// The action.
        action: crate::ids::ActionId,
        /// Chance.
        percent: u8,
    },
    /// A share of the physical damage it deals comes back as HP and MP.
    Drain {
        /// HP, percent of the damage.
        hp: u8,
        /// MP, percent of the damage.
        mp: u8,
    },
    /// A share of the close-range physical damage it takes goes back to the
    /// striker.
    Thorns {
        /// Percent.
        percent: u8,
    },
    /// A chance for an action to cost half its MP.
    Channel {
        /// Chance.
        percent: u8,
    },
    /// Its actions cost less MP.
    Thrift {
        /// Percent off.
        percent: u8,
    },
    /// Damage taken from anyone is higher: the price of a piece that gives
    /// much.
    Frailty {
        /// Percent.
        percent: u8,
    },
    /// After each of its own actions, a chance to fall into a status itself
    /// (a cursed piece: a mask that lulls its wearer to sleep).
    Misfortune {
        /// The status.
        status: StatusKind,
        /// Chance.
        percent: u8,
        /// How long it lasts.
        duration_ticks: u16,
    },
    /// Revived, it comes back with full HP and MP.
    FullRevival,
    /// Knocking out a foe restores some of its HP and MP.
    Triumph {
        /// HP, percent of its max HP.
        hp: u8,
        /// MP, percent of its max MP.
        mp: u8,
    },
    /// Each ally of its side that falls gives it a Frenzy stack
    /// ([`StatusKind::Frenzy`]): its physical damage `percent` higher a
    /// stack.
    Frenzy {
        /// Percent a stack.
        percent: u8,
    },
    /// With no ally standing, its gauge fills `percent` slower (a chief
    /// lost without its pack).
    Forlorn {
        /// Percent slower.
        percent: u8,
    },
    /// Its spells of `element` that hurt a foe bring `status` on a chance
    /// (each target its own roll, resisted by Luck).
    SpellStatus {
        /// The element of the spells.
        element: crate::element::Element,
        /// The status.
        status: StatusKind,
        /// Chance, before Luck.
        accuracy: u8,
        /// How long it lasts.
        duration_ticks: u16,
    },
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

/// How long a night at the inn lasts: 300 s of battle.
pub const WELL_RESTED_TICKS: u16 = 3_000;

/// A status currently on a combatant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActiveStatus {
    pub(crate) kind: StatusKind,
    /// `None` for statuses that end on an event rather than a timer.
    pub(crate) timer: Option<StatusTimer>,
    /// Ticks since the last pulse (Poison, Regen, Bleeding, Burn, an MP
    /// drain).
    pub(crate) pulse_ticks: u16,
    /// How strong it is, as the status says (percent, points, damage).
    pub(crate) potency: u16,
    /// Stacks, for the statuses that pile up (Break).
    pub(crate) stacks: u8,
    /// Who put it there, for the statuses that point back (Provoked,
    /// Redemption, Electrified).
    pub(crate) by: Option<crate::ids::CombatantId>,
    /// The element it is about (Elemental Seal, an Element Aura).
    pub(crate) element: Option<crate::element::Element>,
    /// MP it drains every 5 s (Aegis, Arcane Barrier).
    pub(crate) drain: u16,
    /// Max HP and MP it added (a Blessing), taken back when it ends.
    pub(crate) hp_boost: u32,
    pub(crate) mp_boost: u16,
    /// An Impetus: the gauge fill now running is hasted and spends a charge
    /// when full.
    pub(crate) counting: bool,
}

impl ActiveStatus {
    /// The pulses it still has to give, one every `every` ticks, before its
    /// timer runs out (none without a timer).
    pub(crate) fn pulses_left(&self, every: u16) -> u16 {
        let Some(timer) = self.timer else {
            return 0;
        };
        let next = every.saturating_sub(self.pulse_ticks).max(1);
        if timer.remaining_ticks < next {
            0
        } else {
            1 + (timer.remaining_ticks - next) / every
        }
    }

    pub(crate) fn new(kind: StatusKind, duration_ticks: Option<u16>) -> Self {
        Self {
            kind,
            timer: duration_ticks.map(|ticks| StatusTimer {
                remaining_ticks: ticks,
                duration_ticks: ticks,
            }),
            pulse_ticks: 0,
            potency: 0,
            stacks: 1,
            by: None,
            element: None,
            drain: 0,
            hp_boost: 0,
            mp_boost: 0,
            counting: false,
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
            StatusKind::Stun => 18,
            StatusKind::Provoked => 19,
            StatusKind::Break => 20,
            StatusKind::Bleeding => 21,
            StatusKind::Disease => 22,
            StatusKind::Blind => 23,
            StatusKind::Burn => 24,
            StatusKind::Freeze => 25,
            StatusKind::Electrified => 26,
            StatusKind::ShadowBind => 27,
            StatusKind::Weakened => 28,
            StatusKind::Redemption => 29,
            StatusKind::ReflectShield => 30,
            StatusKind::Aegis => 31,
            StatusKind::Blessing => 32,
            StatusKind::MindElevation => 33,
            StatusKind::Fortress => 34,
            StatusKind::EagleEye => 35,
            StatusKind::QuickReload => 36,
            StatusKind::SteadyAim => 37,
            StatusKind::LightStep => 38,
            StatusKind::Camouflage => 39,
            StatusKind::BattleCry => 40,
            StatusKind::SacredWeapon => 41,
            StatusKind::ArcaneBarrier => 42,
            StatusKind::UnbreakableOath => 43,
            StatusKind::ElementalSeal => 44,
            StatusKind::SacredVeil => 45,
            StatusKind::ElementAura => 46,
            StatusKind::Serenity => 47,
            StatusKind::Studied => 48,
            StatusKind::Marked => 49,
            StatusKind::Steadfast => 50,
            StatusKind::Impetus => 51,
            StatusKind::WellRested => 52,
            StatusKind::Frenzy => 53,
            StatusKind::ElementalBarrier => 54,
        };
        for (index, kind) in StatusKind::ALL.into_iter().enumerate() {
            assert_eq!(position(kind), index);
        }
    }
}
