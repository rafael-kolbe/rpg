//! Body size and weapon kinds: how hard a kind of weapon hits a target of
//! each size (`PLAN.md` §4, "Tamanho × tipo de arma"). The table is the
//! pre-renewal Ragnarok Online one, copied on purpose (tested in play);
//! crossbows and blowpipes are our own.

use serde::{Deserialize, Serialize};

/// How big a combatant is. Characters are medium.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// Small (a rat, a bat, a wisp).
    Small,
    /// Medium (a person, a wolf, a goblin).
    #[default]
    Medium,
    /// Large (a troll, a boar, a gargoyle).
    Large,
}

/// What sets a kind of weapon apart besides its size multipliers, added to
/// whoever wields it ([`WeaponKind::signature`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeaponSignature {
    /// Critical chance, in percentage points.
    pub critical_chance: u8,
    /// Critical damage, in basis points on top of the 130% base.
    pub critical_damage: u16,
    /// Share of the target's Defense a blow ignores, percent.
    pub ignore_defense: u8,
    /// Points added to the chance of the statuses its user causes.
    pub status_chance: u8,
}

/// The kind of weapon in hand, which sets its size multipliers.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
    /// No weapon: a monster's claws and teeth, a bare hand.
    #[default]
    Unarmed,
    /// A dagger.
    Dagger,
    /// A one-handed sword.
    Sword,
    /// A two-handed sword.
    Greatsword,
    /// A spear, one- or two-handed.
    Spear,
    /// An axe, one- or two-handed.
    Axe,
    /// A mace.
    Mace,
    /// A staff or a scepter.
    Staff,
    /// Knuckles.
    Knuckle,
    /// A katar.
    Katar,
    /// A bow.
    Bow,
    /// A crossbow.
    Crossbow,
    /// A blowpipe.
    Blowpipe,
}

impl WeaponKind {
    /// Whether it takes both hands (no shield beside it).
    #[must_use]
    pub fn two_handed(self) -> bool {
        matches!(
            self,
            Self::Greatsword | Self::Spear | Self::Axe | Self::Staff | Self::Bow | Self::Crossbow
        )
    }

    /// Its base hit, in percent: what the wielder's Precision is multiplied
    /// by (`PLAN.md`, Acerto). Light and quick weapons above 100, heavy ones
    /// below: 110% a dagger or a katar, 85% an axe.
    #[must_use]
    pub fn accuracy(self) -> u8 {
        match self {
            Self::Dagger | Self::Katar => 110,
            Self::Bow | Self::Blowpipe => 105,
            Self::Unarmed | Self::Sword | Self::Spear | Self::Knuckle => 100,
            Self::Staff | Self::Mace => 95,
            Self::Greatsword | Self::Crossbow => 90,
            Self::Axe => 85,
        }
    }

    /// What this kind of weapon does that others do not: the dagger's and
    /// the spear's critical chance, the axe's critical damage, the mace's
    /// and the crossbow's way past armor, the blowpipe's toxins. (Its Attack
    /// is each weapon's own, in the content.)
    #[must_use]
    pub fn signature(self) -> WeaponSignature {
        let none = WeaponSignature::default();
        match self {
            Self::Dagger => WeaponSignature {
                critical_chance: 15,
                ..none
            },
            Self::Sword | Self::Bow => WeaponSignature {
                critical_chance: 5,
                ..none
            },
            Self::Spear => WeaponSignature {
                critical_chance: 10,
                ..none
            },
            Self::Axe => WeaponSignature {
                critical_damage: 5_000,
                ..none
            },
            Self::Mace => WeaponSignature {
                ignore_defense: 30,
                ..none
            },
            Self::Crossbow => WeaponSignature {
                ignore_defense: 15,
                ..none
            },
            Self::Blowpipe => WeaponSignature {
                status_chance: 15,
                ..none
            },
            Self::Unarmed | Self::Greatsword | Self::Staff | Self::Knuckle | Self::Katar => none,
        }
    }

    /// Percent of the damage a blow of this kind deals to a target of
    /// `size`.
    #[must_use]
    pub fn against(self, size: Size) -> u8 {
        let [small, medium, large] = self.sizes();
        match size {
            Size::Small => small,
            Size::Medium => medium,
            Size::Large => large,
        }
    }

    /// Its size table: percent of the damage against a small, a medium and
    /// a large target.
    #[must_use]
    pub fn sizes(self) -> [u8; 3] {
        match self {
            Self::Unarmed | Self::Staff => [100, 100, 100],
            Self::Dagger | Self::Blowpipe => [100, 75, 50],
            Self::Sword | Self::Katar => [75, 100, 75],
            Self::Greatsword | Self::Spear => [75, 75, 100],
            Self::Axe => [50, 75, 100],
            Self::Mace | Self::Crossbow => [75, 100, 100],
            Self::Knuckle | Self::Bow => [100, 100, 75],
        }
    }
}

/// The size multiplier of a physical blow, in percent, after `relief`
/// points of Size Reading: a penalty shrinks, never past 100%.
#[must_use]
pub fn size_percent(weapon: WeaponKind, size: Size, relief: u8) -> u8 {
    let base = weapon.against(size);
    if base >= 100 {
        base
    } else {
        base.saturating_add(relief).min(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_weapon_has_its_size_table() {
        assert_eq!(WeaponKind::Dagger.against(Size::Large), 50);
        assert_eq!(WeaponKind::Axe.against(Size::Small), 50);
        assert_eq!(WeaponKind::Crossbow.against(Size::Small), 75);
        assert_eq!(WeaponKind::Knuckle.against(Size::Medium), 100);
        assert_eq!(WeaponKind::Unarmed.against(Size::Large), 100);
    }

    #[test]
    fn size_reading_shrinks_a_penalty_but_never_passes_100() {
        assert_eq!(size_percent(WeaponKind::Dagger, Size::Large, 20), 70);
        assert_eq!(size_percent(WeaponKind::Sword, Size::Small, 40), 100);
        assert_eq!(size_percent(WeaponKind::Sword, Size::Medium, 20), 100);
    }
}
