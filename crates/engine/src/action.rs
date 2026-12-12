//! What an action does: its category, targets, cost and effect. Items are
//! actions too: an [`ItemDef`] points at the action it performs.

use serde::{Deserialize, Serialize};

use crate::element::Element;
use crate::ids::{ActionId, ItemId};
use crate::status::StatusKind;

/// Definition of an action, loaded from `content/actions.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionDef {
    /// Which command performs it; decides what Silence and Exhaust block.
    pub category: ActionCategory,
    /// Who it can be aimed at.
    pub target: TargetRule,
    /// MP spent when it executes.
    #[serde(default)]
    pub mp_cost: u16,
    /// Whether `mp_cost` is paid once per target reached (a spell on every
    /// foe costing more the more foes stand).
    #[serde(default)]
    pub mp_per_target: bool,
    /// What happens to each target.
    pub effect: Effect,
    /// A second effect on each target, right after the first (a strike that
    /// also paralyzes; a barrier that also shields from magic).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub also: Option<Box<Effect>>,
    /// A close-range blow (a sword, a claw): it cannot reach a flying
    /// target ([`crate::StatusKind::Flight`]).
    #[serde(default)]
    pub melee: bool,
    /// How many foes a [`TargetRule::RandomEnemies`] action strikes; for
    /// any other rule, how many blows each target takes in the same action
    /// (two cuts, three bolts).
    #[serde(default = "one_hit")]
    pub hits: u8,
    /// An attribute that strengthens one part of it, besides the one the
    /// formula uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary: Option<Secondary>,
    /// What a hero's skill adds to the plain action: more targets, sure
    /// hits, what it needs in hand.
    #[serde(default, skip_serializing_if = "Shape::is_plain")]
    pub shape: Shape,
}

/// The extras of an action beyond its effect, mostly from a skill's level
/// and traits. All off by default.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent yes/no traits from content, not states of a machine"
)]
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Shape {
    /// Targets beside the chosen one, for a single-target action.
    pub extra_targets: u8,
    /// How those extra targets are found.
    pub spread: Spread,
    /// Never misses: evasion does not count.
    pub sure_hit: bool,
    /// Neither Guard nor a Barrier softens it.
    pub pierce: bool,
    /// Share of the target's Defense it ignores, percent.
    pub ignore_defense: u8,
    /// Critical chance added (a technic) or echo chance added (a spell),
    /// percent.
    pub critical_bonus: u8,
    /// After it, the user's gauge starts at this percent instead of empty.
    pub gauge_after: u8,
    /// After it, the user's next gauge fill is this percent slower: the
    /// price of a great blow, the foe's chance to recover.
    pub slow_after: u8,
    /// Needs a shield in hand.
    pub needs_shield: bool,
    /// Weapons it needs in hand; empty for any.
    pub weapons: Vec<crate::size::WeaponKind>,
    /// Strikes with the element of the weapon in hand, and needs one.
    pub weapon_element: bool,
    /// The target's size does not matter (Master's Art).
    pub ignore_size: bool,
    /// Power added for each level of the mastery of the weapon in hand
    /// (the hero's own version carries it already added).
    pub mastery_power: u8,
    /// Extra damage on a foe weak to the blow's element, percent.
    pub weakness_bonus: u8,
    /// The element the status it brings is about (an Element Aura); none:
    /// the weapon's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_element: Option<Element>,
    /// Strikes the lower of the target's Defense and Magic Defense.
    pub lower_defense: bool,
    /// On a burning target, ends the Burn and adds to the blow this percent
    /// of the damage the Burn had left to deal; on any other, the blow
    /// deals half.
    pub consumes_burn: u8,
}

impl Shape {
    /// Nothing beyond the plain action.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}

/// How a single-target action finds its extra targets.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spread {
    /// The chosen target's neighbors in the line.
    #[default]
    Neighbors,
    /// Others of that side, at random.
    Random,
}

/// An attribute that strengthens one part of an action: 1% more every 5
/// points of it (+51% at 255). A Paladin's shield blow hits harder with
/// Vitality; a curse lands more often with Spirit.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Secondary {
    /// The attribute.
    pub attribute: Attribute,
    /// What it strengthens.
    pub boosts: Boosted,
}

/// A primary attribute, by name.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attribute {
    /// [`crate::Attributes::strength`].
    Strength,
    /// [`crate::Attributes::dexterity`].
    Dexterity,
    /// [`crate::Attributes::agility`].
    Agility,
    /// [`crate::Attributes::vitality`].
    Vitality,
    /// [`crate::Attributes::magic`].
    Magic,
    /// [`crate::Attributes::spirit`].
    Spirit,
    /// [`crate::Attributes::luck`].
    Luck,
}

/// The part of an action a [`Secondary`] attribute strengthens.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boosted {
    /// The damage it deals.
    Damage,
    /// The HP it heals.
    Healing,
    /// The chance its status takes hold.
    Chance,
    /// How long its status lasts.
    Duration,
}

fn one_hit() -> u8 {
    1
}

/// The command family an action belongs to.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionCategory {
    /// A combatant's basic attack (the Attack command).
    Attack,
    /// A spell (the Magic command). Blocked by Silence.
    Magic,
    /// A physical class technique (the Technic command). Blocked by
    /// Exhaust.
    Technic,
    /// What an item does when used (the Item command).
    Item,
}

/// Who an action can be aimed at, relative to the user.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetRule {
    /// One combatant on the other side.
    SingleEnemy,
    /// Every combatant on the other side.
    AllEnemies,
    /// Some foes drawn at random, `hits` of them (a sweep that catches two).
    RandomEnemies,
    /// One combatant on the user's side (the user included).
    SingleAlly,
    /// One combatant on the user's side, never the user (Redemption).
    OtherAlly,
    /// Every combatant on the user's side.
    AllAllies,
    /// The user only.
    User,
}

impl TargetRule {
    /// Whether the command must name a target.
    #[must_use]
    pub fn needs_target(self) -> bool {
        matches!(self, Self::SingleEnemy | Self::SingleAlly | Self::OtherAlly)
    }

    /// Whether the targets are on the user's own side.
    #[must_use]
    pub fn on_own_side(self) -> bool {
        !matches!(
            self,
            Self::SingleEnemy | Self::AllEnemies | Self::RandomEnemies
        )
    }
}

/// What an action does to each target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Effect {
    /// Physical damage (Attack against Defense); can be critical.
    PhysicalDamage {
        /// Strength of the action; a basic attack is 16.
        power: u16,
        /// Element and its level, if any.
        #[serde(default)]
        element: Option<Element>,
    },
    /// Magical damage (Magic Attack against Magic Defense).
    MagicalDamage {
        /// Strength of the spell.
        power: u16,
        /// Element and its level, if any.
        #[serde(default)]
        element: Option<Element>,
    },
    /// Healing scaled by the user's Magic and level.
    Heal {
        /// Strength of the spell.
        power: u16,
    },
    /// HP restoration (potions): `amount`, or a roll from it to `up_to`.
    RestoreHp {
        /// HP restored (the least of the roll).
        amount: u16,
        /// The most of the roll.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        up_to: Option<u16>,
    },
    /// MP restoration (mana potions): `amount`, or a roll from it to
    /// `up_to`.
    RestoreMp {
        /// MP restored (the least of the roll).
        amount: u16,
        /// The most of the roll.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        up_to: Option<u16>,
    },
    /// Brings a knocked-out ally back.
    Revive {
        /// HP after revival, as a share of max HP, `1..=100`.
        hp_percent: u8,
    },
    /// Inflicts or grants a status.
    ApplyStatus {
        /// The status.
        status: StatusKind,
        /// How long it lasts. Required for every status except Distracted,
        /// which ends on a hit or a full ATB gauge instead.
        #[serde(default)]
        duration_ticks: Option<u16>,
        /// Chance to take hold on an opponent, in percent (`1..=100`), before
        /// the target's Luck resistance. Ignored on allies: buffs always land.
        #[serde(default = "full_accuracy")]
        accuracy: u8,
        /// How strong it is, as the status says (percent, points; a burn's
        /// damage before the user's Magic).
        #[serde(default, skip_serializing_if = "is_zero")]
        potency: u16,
    },
    /// Tries `count` statuses drawn without repeats from `statuses`.
    ApplyRandomStatuses {
        /// What it draws from.
        statuses: Vec<StatusKind>,
        /// How many it tries.
        count: u8,
        /// How long each lasts.
        duration_ticks: u16,
        /// Chance of each, before Luck.
        accuracy: u8,
    },
    /// Takes MP from the target for the user (half from a sturdy boss).
    DrainMp {
        /// MP taken.
        amount: u16,
    },
    /// Gives the target MP.
    GiveMp {
        /// MP given.
        amount: u16,
    },
    /// Takes the target's buffs off.
    Dispel {
        /// How many buffs.
        count: u8,
        /// Chance, before Luck.
        accuracy: u8,
    },
    /// Reveals the target's attributes, weaknesses, resistances and
    /// immunities for the rest of the battle ([`StatusKind::Analyzed`]).
    /// Always works.
    Identify,
    /// Removes statuses (antidotes, Esuna).
    RemoveStatus {
        /// Statuses removed, when present.
        statuses: Vec<StatusKind>,
    },
    /// Consumes another ally: it is knocked out and the user recovers the HP
    /// it had (a Lich feeding on its summon).
    Devour,
    /// Raises a knocked-out ally as another creature, at full HP: the
    /// encounter's form `into` takes its place.
    Reanimate {
        /// Key of the form in [`crate::Encounter::forms`].
        into: String,
    },
    /// Calls new allies into the battle: `count` of them join the user's
    /// side, each drawn at random from `forms`, as long as fewer than `upTo`
    /// of that side stand. Each takes the place of a fallen ally when there
    /// is one (the formation keeps its shape), or a new place otherwise.
    Summon {
        /// Keys of the forms in [`crate::Encounter::forms`] it may call.
        forms: Vec<String>,
        /// Most combatants standing on the side, the user included.
        up_to: u8,
        /// How many at once.
        #[serde(default = "one")]
        count: u8,
        /// Forms of which one alone may stand at a time among the ones it
        /// called: while one stands, the draw skips it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        single: Vec<String>,
    },
    /// Takes one random item from the party's bag, at the skill's own
    /// chance. The thief keeps it until it flees ([`Effect::Flee`]) or falls
    /// (then the party gets it back).
    Steal {
        /// Chance, in percent.
        chance: u8,
    },
    /// The user leaves the battle, with whatever it stole (a bandit's Run
    /// Away).
    Flee,
    /// True Damage: `percent` of the target's current HP. Outside the
    /// elemental table and every rule of a blow: no element, defense,
    /// barrier, cut, immunity or roll changes it, and it never misses.
    TrueDamage {
        /// Share of the current HP, `1..=100`.
        percent: u8,
    },
}

fn full_accuracy() -> u8 {
    100
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(value: &u16) -> bool {
    *value == 0
}

fn one() -> u8 {
    1
}

/// The least and most of a restoration roll (`amount` alone when it has no
/// `up_to`).
#[must_use]
pub fn restore_range(amount: u16, up_to: Option<u16>) -> (u16, u16) {
    let most = up_to.unwrap_or(amount).max(amount);
    (amount, most)
}

impl Effect {
    /// Whether this effect is aimed at knocked-out combatants.
    #[must_use]
    pub fn targets_knocked_out(&self) -> bool {
        matches!(self, Self::Revive { .. } | Self::Reanimate { .. })
    }

    /// Whether a spell with this effect can echo (the spell's critical): it
    /// deals damage, heals, or brings or cures statuses. Revivals, summons
    /// and the like never repeat for free.
    #[must_use]
    pub fn echoes(&self) -> bool {
        matches!(
            self,
            Self::PhysicalDamage { .. }
                | Self::MagicalDamage { .. }
                | Self::Heal { .. }
                | Self::ApplyStatus { .. }
                | Self::ApplyRandomStatuses { .. }
                | Self::RemoveStatus { .. }
        )
    }

    /// Whether it deals damage.
    #[must_use]
    pub fn deals_damage(&self) -> bool {
        matches!(
            self,
            Self::PhysicalDamage { .. } | Self::MagicalDamage { .. }
        )
    }

    /// The element of a damaging effect, if any.
    #[must_use]
    pub fn element(&self) -> Option<Element> {
        match self {
            Self::PhysicalDamage { element, .. } | Self::MagicalDamage { element, .. } => *element,
            Self::Heal { .. }
            | Self::RestoreHp { .. }
            | Self::RestoreMp { .. }
            | Self::Revive { .. }
            | Self::ApplyStatus { .. }
            | Self::ApplyRandomStatuses { .. }
            | Self::DrainMp { .. }
            | Self::GiveMp { .. }
            | Self::Dispel { .. }
            | Self::RemoveStatus { .. }
            | Self::Identify
            | Self::Devour
            | Self::Reanimate { .. }
            | Self::Summon { .. }
            | Self::Steal { .. }
            | Self::Flee
            | Self::TrueDamage { .. } => None,
        }
    }
}

/// How the target's element changed a hit ([`crate::element::outcome`]),
/// shown over it.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Affinity {
    /// Took more than the plain damage.
    Weak,
    /// Took less than the plain damage.
    Resist,
    /// Took none: its element beats the attack's, or it shrugs off the
    /// action's category.
    Immune,
}

/// Definition of an item, loaded from `content/items.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemDef {
    /// The action performed when the item is used; its category must be
    /// [`ActionCategory::Item`].
    pub action: ActionId,
    /// How rare the item is (its color); the battle ignores it.
    #[serde(default)]
    pub rarity: Rarity,
    /// Its listed price in kalds (shops buy it back for a fifth); the
    /// battle ignores it.
    #[serde(default)]
    pub price: u32,
}

/// How rare an item or a piece of equipment is, shown by its color (`PLAN.md`,
/// Raridade de itens). A Unique one exists once per account.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    /// Gray.
    #[default]
    Common,
    /// Blue.
    Rare,
    /// Purple.
    Epic,
    /// Orange.
    Legendary,
    /// Red: one per account, dropped once at most.
    Unique,
}

/// Where actions and items sit in the battle menus, loaded from
/// `content/menus.json`. Each list is read row by row into a grid three
/// wide, offensive first, then support, then ailments. A spell or technic
/// keeps its place for every hero: one not learned yet leaves a gap, so a
/// player always finds the same spell in the same spot.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MenuOrder {
    /// Spells of the Magic menu.
    pub magic: Vec<ActionId>,
    /// Technics of the Technic menu.
    pub technic: Vec<ActionId>,
    /// Items of the Item menu.
    pub items: Vec<ItemId>,
}
