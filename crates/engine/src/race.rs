//! Races: what kind of being a combatant is (`PLAN.md`, Raças). Gear and
//! skills strike harder at a race or ward against it.

use serde::{Deserialize, Serialize};

/// What kind of being a combatant is. Heroes are [`Race::Humanoid`].
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Race {
    /// Two legs, two arms, a face: the heroes, bandits, goblins, dwarves,
    /// orcs, trolls, cyclopes.
    Humanoid,
    /// Wolves, boars, rats, bears.
    Beast,
    /// What flies on wings: birds, harpies, bats.
    WingedBeast,
    /// Lizards, snakes, crocodiles.
    Reptile,
    /// Fish, crabs, what lives in water.
    Aquatic,
    /// Beetles, spiders, wasps.
    Insect,
    /// Living plants and fungi.
    Plant,
    /// Slimes, oozes, what has no fixed shape.
    Amorphous,
    /// The walking dead: skeletons, zombies, liches.
    Undead,
    /// Ghosts, wisps, souls without a body.
    Spirit,
    /// Demons and fiends.
    Demon,
    /// Beings of the heavens.
    Celestial,
    /// Dragons, wyverns, drakes.
    Dragon,
    /// Elementals: water, fire, earth, wind given a will.
    Elemental,
    /// Golems, gargoyles, animated things.
    Construct,
}

impl Race {
    /// Every race, in the wiki's order.
    pub const ALL: [Self; 15] = [
        Self::Humanoid,
        Self::Beast,
        Self::WingedBeast,
        Self::Reptile,
        Self::Aquatic,
        Self::Insect,
        Self::Plant,
        Self::Amorphous,
        Self::Undead,
        Self::Spirit,
        Self::Demon,
        Self::Celestial,
        Self::Dragon,
        Self::Elemental,
        Self::Construct,
    ];
}
