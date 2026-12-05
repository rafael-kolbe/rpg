//! The Mastery Tree of each class (`PLAN.md` §4, "Mastery Tree"): its
//! skills, their five levels and the choices each level offers, what each
//! needs before it, and what a build costs in Mastery points.
//!
//! The rules are written here; `content/world/trees.json` holds the trees.
//! A hero's technics and spells are its skills: each active skill is an
//! action of `content/actions.json` (its level 1), raised by the levels and
//! choices taken; each passive becomes a number on its stats or an engine
//! passive.

use std::collections::BTreeMap;

use engine::{ActionDef, Effect, Element, StatusKind, WeaponKind};
use serde::{Deserialize, Serialize};

use crate::ids::{ClassId, SkillId};

/// Mastery points a character ends with: one per Mastery level (75) and one
/// more every 5 levels (15).
pub const MASTERY_POINTS: u32 = 90;

/// Points a technic or spell costs to reach each level: 1/1/2/2/3.
const ACTIVE_COSTS: [u32; 5] = [1, 1, 2, 2, 3];
/// Points a passive costs to reach each level: 1 each.
const PASSIVE_COSTS: [u32; 5] = [1, 1, 1, 1, 1];

/// Levels of every skill.
pub const SKILL_LEVELS: usize = 5;

/// The highest level a prerequisite may ask for.
pub const MAX_PREREQUISITE_LEVEL: u8 = 3;

/// A class's tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TreeDef {
    /// Its paths, in the order the wiki shows them (name:
    /// `ui-wiki-path-<id>`).
    pub paths: Vec<String>,
    /// Every skill (name: `skill-<id>`).
    pub skills: BTreeMap<SkillId, SkillDef>,
}

/// One skill of a tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkillDef {
    /// Technic, spell or passive.
    pub kind: SkillKind,
    /// The path it belongs to.
    pub path: String,
    /// One of the class's main skills, the end of a path.
    #[serde(default)]
    pub core: bool,
    /// It heals rather than hurts: its damage steps are healing.
    #[serde(default)]
    pub heals: bool,
    /// What a passive does, its number taken from the level's numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passive: Option<PassiveEffect>,
    /// Where the tree diagram draws it: column, row.
    pub at: [u8; 2],
    /// Skills needed first, with the level each must reach (`1..=3`).
    #[serde(default)]
    pub requires: BTreeMap<SkillId, u8>,
    /// The five levels: what each offers to choose from.
    pub levels: Vec<Vec<LevelOption>>,
}

/// What a passive skill does. Its numbers (`percent`, `accuracy`,
/// `points`) are the level's.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum PassiveEffect {
    /// More damage (`percent`) and accuracy (`accuracy`) with these weapons.
    WeaponMastery {
        /// The weapons.
        weapons: Vec<WeaponKind>,
    },
    /// Size penalties shrink (`points`).
    SizeReading,
    /// A chance to strike back after a physical hit (`percent`).
    Counterattack,
    /// More Defense (and Magic Defense) (`percent`).
    Toughness {
        /// Only with a shield.
        #[serde(default)]
        needs_shield: bool,
        /// Magic Defense too.
        #[serde(default)]
        magic: bool,
    },
    /// More max HP (`percent`).
    MaxHp,
    /// More max MP (`percent`).
    MaxMp,
    /// More damage of some elements (`percent`); none listed: the weapon's.
    ElementBoost {
        /// The elements.
        #[serde(default)]
        elements: Vec<Element>,
    },
    /// Less damage taken of the weapon's element (`percent`).
    ElementWard,
    /// Statuses take hold more often (`percent`), and more accuracy
    /// (`accuracy`), with these weapons.
    StatusChance {
        /// The weapons.
        weapons: Vec<WeaponKind>,
    },
    /// Hostile statuses take hold less often (`percent`).
    StatusResist,
    /// More damage on a foe with a hostile status (`percent`).
    DamageVsAfflicted,
    /// More damage on a foe of an element (`percent`).
    DamageVsElement {
        /// The element.
        element: Element,
    },
    /// More healing received (`percent`).
    HealReceived,
    /// Allies take less damage while it stands (`percent`).
    ProtectiveAura,
    /// Below half HP, more Defense and Magic Defense (`percent`).
    Martyrdom,
    /// Spells echo more often (`percent`).
    EchoChance,
    /// A status it causes works harder (`percent`).
    StatusBoost {
        /// The status.
        status: StatusKind,
    },
    /// Knocking out a foe restores HP (`percent` of max HP).
    Triumph,
    /// Physical damage dealt comes back as HP (`percent`).
    Drain,
    /// More critical chance with any weapon (`percent`).
    Critical,
    /// A chance for an action to cost half its MP (`percent`).
    Channel,
    /// A chance to halve a physical hit (`percent`).
    Guard {
        /// Only with a shield.
        #[serde(default)]
        needs_shield: bool,
    },
}

/// A hero's Mastery: its level, experience and skills.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroMastery {
    /// Mastery level, `0..=75`.
    #[serde(default)]
    pub level: u8,
    /// Experience toward the next Mastery level.
    #[serde(default)]
    pub xp: u32,
    /// Skills and, for each level reached, the option chosen there.
    #[serde(default)]
    pub skills: BTreeMap<SkillId, Vec<u8>>,
}

/// Highest Mastery level.
pub const MAX_MASTERY: u8 = 75;

/// Experience from Mastery `level` to the next: `77 × (level + 1)³`, so a
/// hero reaches about Mastery 62 at base level 99 (`PLAN.md`, Progressão).
#[must_use]
pub fn mastery_xp_to_next(level: u8) -> u32 {
    77 * (u32::from(level) + 1).pow(3)
}

/// Mastery experience gathered in all: every Mastery level up to `level`
/// plus `xp` toward the next.
#[must_use]
pub fn total_mastery_xp(level: u8, xp: u32) -> u32 {
    (0..level)
        .map(mastery_xp_to_next)
        .sum::<u32>()
        .saturating_add(xp)
}

/// Mastery points of a Mastery level: one a level, one more every 5.
#[must_use]
pub fn points_at(level: u8) -> u32 {
    u32::from(level) + u32::from(level / 5)
}

impl HeroMastery {
    /// The level of `skill`, 0 when not learned.
    #[must_use]
    pub fn level_of(&self, skill: &SkillId) -> u8 {
        self.skills
            .get(skill)
            .map_or(0, |picks| u8::try_from(picks.len()).unwrap_or(u8::MAX))
    }

    /// Points spent on the tree.
    #[must_use]
    pub fn spent(&self, tree: &TreeDef) -> u32 {
        self.skills
            .iter()
            .filter_map(|(id, picks)| {
                let skill = tree.skills.get(id)?;
                Some(cost_to(
                    skill.kind,
                    u8::try_from(picks.len()).unwrap_or(u8::MAX),
                ))
            })
            .sum()
    }

    /// Points left to spend.
    #[must_use]
    pub fn free_points(&self, tree: &TreeDef) -> u32 {
        points_at(self.level).saturating_sub(self.spent(tree))
    }

    /// Adds Mastery experience; returns the levels gained.
    pub fn gain_xp(&mut self, xp: u32) -> u8 {
        let before = self.level;
        self.xp = self.xp.saturating_add(xp);
        while self.level < MAX_MASTERY && self.xp >= mastery_xp_to_next(self.level) {
            self.xp -= mastery_xp_to_next(self.level);
            self.level += 1;
        }
        if self.level == MAX_MASTERY {
            self.xp = 0;
        }
        self.level - before
    }

    /// Whether `skill` can go one level up now, with option `pick` there:
    /// the point cost and the prerequisites.
    ///
    /// # Errors
    ///
    /// Why it cannot.
    pub fn check_raise(&self, tree: &TreeDef, skill: &SkillId, pick: u8) -> Result<(), RaiseError> {
        let def = tree.skills.get(skill).ok_or(RaiseError::UnknownSkill)?;
        let level = self.level_of(skill);
        if usize::from(level) >= SKILL_LEVELS {
            return Err(RaiseError::AtMax);
        }
        let options = &def.levels[usize::from(level)];
        if usize::from(pick) >= options.len() {
            return Err(RaiseError::NoSuchChoice);
        }
        let missing = def
            .requires
            .iter()
            .any(|(needed, &at)| self.level_of(needed) < at);
        if missing {
            return Err(RaiseError::Prerequisites);
        }
        let cost = cost_to(def.kind, level + 1) - cost_to(def.kind, level);
        if self.free_points(tree) < cost {
            return Err(RaiseError::NoPoints);
        }
        Ok(())
    }

    /// Raises `skill` one level with option `pick`.
    ///
    /// # Errors
    ///
    /// Why it cannot ([`HeroMastery::check_raise`]).
    pub fn raise(&mut self, tree: &TreeDef, skill: &SkillId, pick: u8) -> Result<(), RaiseError> {
        self.check_raise(tree, skill, pick)?;
        self.skills.entry(skill.clone()).or_default().push(pick);
        Ok(())
    }

    /// Takes every point back.
    pub fn reset(&mut self) {
        self.skills.clear();
    }
}

/// Why a skill cannot go up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum RaiseError {
    /// Not a skill of the hero's class.
    #[error("unknown skill")]
    UnknownSkill,
    /// Already at level 5.
    #[error("already at its highest level")]
    AtMax,
    /// The level has no such option.
    #[error("no such choice")]
    NoSuchChoice,
    /// A skill it needs is not high enough.
    #[error("prerequisites missing")]
    Prerequisites,
    /// Not enough Mastery points.
    #[error("not enough points")]
    NoPoints,
}

/// The hero's version of an active skill: the action of level 1, raised by
/// the options chosen at each level (`picks`).
#[must_use]
pub fn skill_action(template: &ActionDef, skill: &SkillDef, picks: &[u8]) -> ActionDef {
    let mut def = template.clone();
    for (index, &pick) in picks.iter().enumerate().skip(1) {
        let Some(option) = skill
            .levels
            .get(index)
            .and_then(|o| o.get(usize::from(pick)))
        else {
            continue;
        };
        apply_option(&mut def, option);
    }
    def
}

/// What one chosen option adds to an action.
fn apply_option(def: &mut ActionDef, option: &LevelOption) {
    let n = |name: &str| option.number(name);
    let as_u16 = |v: u32| u16::try_from(v).unwrap_or(u16::MAX);
    let as_u8 = |v: u32| u8::try_from(v).unwrap_or(u8::MAX);
    match option.pick {
        Trait::Damage | Trait::MoreDamage | Trait::MostDamage => add_power(def, as_u16(n("power"))),
        Trait::Target | Trait::MoreTarget => {
            let more = if option.pick == Trait::MoreTarget {
                2
            } else {
                1
            };
            def.shape.extra_targets = def.shape.extra_targets.saturating_add(more);
            def.mp_cost = def.mp_cost.saturating_add(as_u16(n("mp")));
        }
        Trait::Hit | Trait::MoreHits => {
            def.hits = def.hits.saturating_add(as_u8(n("hits")));
            def.mp_cost = def.mp_cost.saturating_add(as_u16(n("mp")));
        }
        Trait::Critical | Trait::MoreCritical | Trait::Echo | Trait::MoreEcho => {
            def.shape.critical_bonus = def.shape.critical_bonus.saturating_add(as_u8(n("percent")));
        }
        Trait::LessMp | Trait::MuchLessMp => {
            def.mp_cost = def.mp_cost.saturating_sub(as_u16(n("mp"))).max(1);
        }
        Trait::Status | Trait::MoreStatus => {
            // On its own side a status always lands: the chance is that of
            // what it does (a Cover's chance to take a blow).
            let own_side = def.target.on_own_side();
            with_status(def, |status| match status {
                Effect::ApplyStatus { potency, .. } if own_side => {
                    *potency = potency.saturating_add(as_u16(n("percent")));
                }
                Effect::ApplyStatus { accuracy, .. }
                | Effect::ApplyRandomStatuses { accuracy, .. }
                | Effect::Dispel { accuracy, .. } => {
                    *accuracy = accuracy.saturating_add(as_u8(n("percent"))).min(100);
                }
                _ => {}
            });
        }
        Trait::Duration | Trait::MoreDuration => add_seconds(def, n("seconds")),
        Trait::Effect | Trait::MoreEffect => {
            for (name, &value) in &option.numbers {
                apply_effect_number(def, name, value);
            }
        }
        Trait::Unlock => {}
    }
}

/// What a +effect number raises: a status's time (`seconds`), its strength
/// (`percent`, `points`, `burn`, `share`), how many statuses (`statuses`),
/// MP moved (`amount`), or the MP an endless buff drains (`drain`, taken
/// off).
fn apply_effect_number(def: &mut ActionDef, name: &str, value: u32) {
    let value16 = u16::try_from(value).unwrap_or(u16::MAX);
    match name {
        "seconds" => add_seconds(def, value),
        "statuses" => with_status(def, |status| {
            if let Effect::ApplyRandomStatuses { count, .. } = status {
                *count = count.saturating_add(u8::try_from(value).unwrap_or(u8::MAX));
            }
        }),
        "amount" => match &mut def.effect {
            Effect::DrainMp { amount } | Effect::GiveMp { amount } => {
                *amount = amount.saturating_add(value16);
            }
            _ => {}
        },
        "drain" => with_status(def, |status| {
            if let Effect::ApplyStatus { potency, .. } = status {
                *potency = potency.saturating_sub(value16).max(1);
            }
        }),
        // A buff that hides it better: a smaller chance to be picked.
        "fewer" => with_status(def, |status| {
            if let Effect::ApplyStatus { potency, .. } = status {
                *potency = potency.saturating_sub(value16);
            }
        }),
        // More of the target's Defense ignored.
        "percent" if def.shape.ignore_defense > 0 => {
            def.shape.ignore_defense = def
                .shape
                .ignore_defense
                .saturating_add(u8::try_from(value).unwrap_or(0))
                .min(100);
        }
        // More of the Burn left taken in at once.
        "percent" if def.shape.consumes_burn > 0 => {
            def.shape.consumes_burn = def
                .shape
                .consumes_burn
                .saturating_add(u8::try_from(value).unwrap_or(0));
        }
        // More on a weakness.
        "percent" if def.shape.weakness_bonus > 0 => {
            def.shape.weakness_bonus = def
                .shape
                .weakness_bonus
                .saturating_add(u8::try_from(value).unwrap_or(0));
        }
        // A gauge that starts fuller after it.
        "percent" if def.shape.gauge_after > 0 => {
            def.shape.gauge_after = def
                .shape
                .gauge_after
                .saturating_add(u8::try_from(value).unwrap_or(0))
                .min(90);
        }
        _ => with_status(def, |status| {
            if let Effect::ApplyStatus { potency, .. } = status {
                *potency = potency.saturating_add(value16);
            }
        }),
    }
}

fn add_power(def: &mut ActionDef, power: u16) {
    match &mut def.effect {
        Effect::PhysicalDamage { power: p, .. }
        | Effect::MagicalDamage { power: p, .. }
        | Effect::Heal { power: p } => *p = p.saturating_add(power),
        _ => {}
    }
}

/// Seconds added to the status the action brings.
fn add_seconds(def: &mut ActionDef, seconds: u32) {
    let ticks = u16::try_from(seconds * 1000 / engine::TICK_MS).unwrap_or(u16::MAX);
    with_status(def, |status| match status {
        Effect::ApplyStatus { duration_ticks, .. } => {
            *duration_ticks = Some(duration_ticks.unwrap_or(0).saturating_add(ticks));
        }
        Effect::ApplyRandomStatuses { duration_ticks, .. } => {
            *duration_ticks = duration_ticks.saturating_add(ticks);
        }
        _ => {}
    });
}

/// Runs `change` on the status the action brings (or takes off, a
/// Dispel): its effect, or its second effect.
fn with_status(def: &mut ActionDef, change: impl Fn(&mut Effect)) {
    let brings = |e: &Effect| {
        matches!(
            e,
            Effect::ApplyStatus { .. } | Effect::ApplyRandomStatuses { .. } | Effect::Dispel { .. }
        )
    };
    if brings(&def.effect) {
        change(&mut def.effect);
    } else if let Some(also) = def.also.as_deref_mut()
        && brings(also)
    {
        change(also);
    }
}

/// What a skill is.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    /// Used through the Technic command; Exhaust blocks it.
    Technic,
    /// Used through the Magic command; Silence blocks it.
    Magic,
    /// Always on.
    Passive,
}

/// One choice a level offers, with its numbers (`power`, `mp`, `percent`,
/// `seconds`…, by name; the wiki writes them through `ui-wiki-trait-<trait>`
/// or the skill's `.effect` message). Every number but level 1's is a step
/// added to what the skill had: a `++` (or `−−`) trait adds two steps, so a
/// skill that takes the level 3 trait and its level 5 double gets three. A
/// passive's levels say what it gives in all at that level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelOption {
    /// The kind of choice.
    #[serde(rename = "trait")]
    pub pick: Trait,
    /// Its numbers.
    #[serde(flatten)]
    pub numbers: BTreeMap<String, u32>,
}

impl LevelOption {
    /// The number called `name`, 0 when absent.
    #[must_use]
    pub fn number(&self, name: &str) -> u32 {
        self.numbers.get(name).copied().unwrap_or(0)
    }
}

/// The kinds of choice a level offers (`PLAN.md`, the five-level pattern).
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trait {
    /// Level 1 of a technic or spell: it is learned (`power`, `mp`).
    Unlock,
    /// More damage or healing (`power` added).
    Damage,
    /// A stronger effect (its potency: how long, how much), as the skill's
    /// `.effect` message says; every level of a passive.
    Effect,
    /// Level 4: twice the level 2 effect step.
    MoreEffect,
    /// Level 3: a better chance for its status to take hold (`percent`
    /// added).
    Status,
    /// Level 5: twice the level 3 step (`percent` added).
    MoreStatus,
    /// Level 3: a self buff that lasts longer (`seconds` added).
    Duration,
    /// Level 5: twice the level 3 step (`seconds` added).
    MoreDuration,
    /// One more target, for more MP (`mp`); on a charge buff, level 3's
    /// other choice beside the +effect, so the charges go to more allies.
    Target,
    /// A charge buff's level 5 choice beside the ++effect: two more targets,
    /// for twice the level 3 MP (`mp`).
    MoreTarget,
    /// Level 3: one more blow in the same action, for more MP (`hits`,
    /// `mp`).
    Hit,
    /// Level 5: twice the level 3 blows and MP (`hits`, `mp`).
    MoreHits,
    /// Level 3: a technic's critical chance (`percent`).
    Critical,
    /// Level 5: twice the level 3 step (`percent`).
    MoreCritical,
    /// Level 3: a spell's echo chance (`percent`).
    Echo,
    /// Level 5: twice the level 3 step (`percent`).
    MoreEcho,
    /// Level 3: cheaper (`mp` taken off).
    LessMp,
    /// Level 5: twice the level 3 saving (`mp` taken off).
    MuchLessMp,
    /// Level 4: twice the level 2 damage step (`power` added).
    MoreDamage,
    /// Level 5: three times the level 2 damage step (`power` added), so every
    /// point spent on damage gives one step, whatever the order.
    MostDamage,
}

/// Points `kind` costs to reach `level` from nothing.
#[must_use]
pub fn cost_to(kind: SkillKind, level: u8) -> u32 {
    let costs = match kind {
        SkillKind::Passive => PASSIVE_COSTS,
        SkillKind::Technic | SkillKind::Magic => ACTIVE_COSTS,
    };
    costs.iter().take(usize::from(level)).sum()
}

/// Levels that `wanted` needs once every prerequisite is added in, each at
/// the higher of what is wanted and what is required. Unknown skills are
/// left out (the validation reports them).
#[must_use]
pub fn with_prerequisites(tree: &TreeDef, wanted: &BTreeMap<SkillId, u8>) -> BTreeMap<SkillId, u8> {
    let mut levels = wanted.clone();
    let mut changed = true;
    while changed {
        changed = false;
        for (skill, &level) in &levels.clone() {
            let Some(def) = tree.skills.get(skill) else {
                continue;
            };
            if level == 0 {
                continue;
            }
            for (needed, &at) in &def.requires {
                let have = levels.entry(needed.clone()).or_insert(0);
                if *have < at {
                    *have = at;
                    changed = true;
                }
            }
        }
    }
    levels
}

/// Points the `levels` cost.
#[must_use]
pub fn points_for(tree: &TreeDef, levels: &BTreeMap<SkillId, u8>) -> u32 {
    levels
        .iter()
        .filter_map(|(skill, &level)| Some(cost_to(tree.skills.get(skill)?.kind, level)))
        .sum()
}

/// What some builds of a tree cost, the numbers its budget rules read.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Budget {
    /// Every skill learned, at the least its prerequisites ask.
    pub learn_all: u32,
    /// Every main skill at level 5, with what they need.
    pub max_cores: u32,
}

/// The [`Budget`] of `tree`.
#[must_use]
pub fn budget(tree: &TreeDef) -> Budget {
    let all = tree.skills.keys().map(|id| (id.clone(), 1)).collect();
    let cores = tree
        .skills
        .iter()
        .filter(|(_, def)| def.core)
        .map(|(id, _)| (id.clone(), 5))
        .collect();
    Budget {
        learn_all: points_for(tree, &with_prerequisites(tree, &all)),
        max_cores: points_for(tree, &with_prerequisites(tree, &cores)),
    }
}

/// Whether `skill` gives charges (`charges` at level 1: a Sacred Veil, an
/// Impetus): its levels follow the charge pattern ([`allowed_charged`]).
fn gives_charges(skill: &SkillDef) -> bool {
    skill.levels.first().is_some_and(|options| {
        options
            .iter()
            .any(|o| o.pick == Trait::Unlock && o.number("charges") > 0)
    })
}

/// The kinds of choice each level of a charge buff may offer: −MP at
/// levels 2 and 4; at 3 and 5, more charges or the same ones on more
/// allies.
fn allowed_charged(level: usize) -> &'static [Trait] {
    match level {
        0 => &[Trait::Unlock],
        1 => &[Trait::LessMp],
        2 => &[Trait::Effect, Trait::Target],
        3 => &[Trait::MuchLessMp],
        _ => &[Trait::MoreEffect, Trait::MoreTarget],
    }
}

/// The kinds of choice each level may offer a technic or spell, by level.
fn allowed(level: usize) -> &'static [Trait] {
    match level {
        0 => &[Trait::Unlock],
        1 => &[Trait::Damage, Trait::Effect],
        3 => &[Trait::MoreDamage, Trait::MoreEffect],
        2 => &[
            Trait::Target,
            Trait::Hit,
            Trait::Critical,
            Trait::Echo,
            Trait::Status,
            Trait::Duration,
            Trait::LessMp,
        ],
        _ => &[
            Trait::Target,
            Trait::MoreHits,
            Trait::MoreCritical,
            Trait::MoreEcho,
            Trait::MoreStatus,
            Trait::MoreDuration,
            Trait::MuchLessMp,
            Trait::MostDamage,
        ],
    }
}

/// Every rule `tree` (of `class`) breaks, as readable sentences.
#[must_use]
pub fn problems(class: &ClassId, tree: &TreeDef) -> Vec<String> {
    let mut problems = Vec::new();
    let mut cells = BTreeMap::new();
    for (id, skill) in &tree.skills {
        let at = format!("trees.json: `{class}` skill `{id}`");
        if !tree.paths.contains(&skill.path) {
            problems.push(format!("{at}: unknown path `{}`", skill.path));
        }
        if let Some(other) = cells.insert(skill.at, id) {
            problems.push(format!("{at}: drawn on the same place as `{other}`"));
        }
        for (needed, &level) in &skill.requires {
            if !tree.skills.contains_key(needed) {
                problems.push(format!("{at}: needs unknown skill `{needed}`"));
            }
            if !(1..=MAX_PREREQUISITE_LEVEL).contains(&level) {
                problems.push(format!(
                    "{at}: needs `{needed}` at level {level}, not 1..=3"
                ));
            }
        }
        problems.extend(level_problems(&at, skill));
    }
    if let Some(id) = tree.skills.keys().find(|id| needs_itself(tree, id)) {
        problems.push(format!(
            "trees.json: `{class}` skill `{id}` needs itself through its prerequisites"
        ));
    }
    let Budget {
        learn_all,
        max_cores,
    } = budget(tree);
    if tree.skills.values().any(|s| s.core) && max_cores <= MASTERY_POINTS {
        problems.push(format!(
            "trees.json: `{class}` can max every main skill with {max_cores} points; \
             it must not fit in {MASTERY_POINTS}"
        ));
    }
    if tree.paths.len() <= 3 && learn_all > MASTERY_POINTS {
        problems.push(format!(
            "trees.json: `{class}` needs {learn_all} points to learn every skill; \
             with up to 3 paths it must fit in {MASTERY_POINTS}"
        ));
    }
    problems
}

/// The options `skill` offers that its levels' pattern does not allow.
fn pattern_problems(at: &str, skill: &SkillDef, charged: bool) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, options) in skill.levels.iter().enumerate() {
        let level = index + 1;
        if options.is_empty() {
            problems.push(format!("{at}: level {level} offers nothing"));
        }
        let fits = |option: &LevelOption| match skill.kind {
            SkillKind::Passive => {
                option.pick == Trait::Effect || (level == 1 && option.pick == Trait::Unlock)
            }
            kind => {
                (if charged {
                    allowed_charged(index)
                } else {
                    allowed(index)
                })
                .contains(&option.pick)
                    && !(matches!(option.pick, Trait::Critical | Trait::MoreCritical)
                        && kind != SkillKind::Technic)
                    && !(matches!(option.pick, Trait::Echo | Trait::MoreEcho)
                        && kind != SkillKind::Magic)
            }
        };
        for option in options.iter().filter(|o| !fits(o)) {
            problems.push(format!(
                "{at}: level {level} cannot offer {:?}",
                option.pick
            ));
        }
    }
    problems
}

/// The five-level pattern: what each level offers, and MP savings that
/// never bring a skill below 40% of its cost.
fn level_problems(at: &str, skill: &SkillDef) -> Vec<String> {
    let mut problems = Vec::new();
    if skill.levels.len() != SKILL_LEVELS {
        problems.push(format!("{at}: has {} levels, not 5", skill.levels.len()));
        return problems;
    }
    let charged = gives_charges(skill);
    problems.extend(pattern_problems(at, skill, charged));
    if skill.kind == SkillKind::Passive {
        return problems;
    }
    let pick = |level: usize, wanted: Trait, number: &str| {
        skill.levels[level - 1]
            .iter()
            .find(|o| o.pick == wanted)
            .map(|o| o.number(number))
    };
    let mp = pick(1, Trait::Unlock, "mp").unwrap_or(0);
    if mp == 0 {
        problems.push(format!("{at}: costs no MP"));
    }
    // A charge buff saves its MP at levels 2 and 4 and grows at 3 and 5.
    let (saving, growth) = if charged { (2, 3) } else { (3, 2) };
    if let Some(less) = pick(saving, Trait::LessMp, "mp")
        && less != mp / 5
    {
        problems.push(format!("{at}: −MP takes off {less}, not a fifth of {mp}"));
    }
    // Level 4 doubles level 2's step and level 5 triples it (damage), or
    // doubles level 3's trait: one step a point on the damage line.
    let steps = [
        (2, Trait::Damage, 4, Trait::MoreDamage, "power", 2),
        (2, Trait::Damage, 5, Trait::MostDamage, "power", 3),
        (
            saving,
            Trait::LessMp,
            saving + 2,
            Trait::MuchLessMp,
            "mp",
            2,
        ),
        (3, Trait::Status, 5, Trait::MoreStatus, "percent", 2),
        (3, Trait::Duration, 5, Trait::MoreDuration, "seconds", 2),
        (3, Trait::Critical, 5, Trait::MoreCritical, "percent", 2),
        (3, Trait::Echo, 5, Trait::MoreEcho, "percent", 2),
        (3, Trait::Hit, 5, Trait::MoreHits, "hits", 2),
        (3, Trait::Hit, 5, Trait::MoreHits, "mp", 2),
        (3, Trait::Target, 5, Trait::MoreTarget, "mp", 2),
    ];
    for (level, single, at_level, multiple, number, times) in steps {
        if let (Some(step), Some(got)) = (
            pick(level, single, number),
            pick(at_level, multiple, number),
        ) && got != times * step
        {
            problems.push(format!(
                "{at}: level {at_level} {multiple:?} adds {got}, not {times} × the {step} of {single:?}"
            ));
        }
    }
    let effect =
        |level: usize, wanted: Trait| skill.levels[level - 1].iter().find(|o| o.pick == wanted);
    if let (Some(single), Some(double)) = (
        effect(growth, Trait::Effect),
        effect(growth + 2, Trait::MoreEffect),
    ) {
        let doubled = double.numbers.len() == single.numbers.len()
            && single
                .numbers
                .iter()
                .all(|(name, &value)| double.number(name) == 2 * value);
        if !doubled {
            problems.push(format!(
                "{at}: level {} ++effect is not twice level {growth}'s",
                growth + 2
            ));
        }
    }
    // Taking both status steps never goes past certain.
    let chance = pick(1, Trait::Unlock, "percent").unwrap_or(0)
        + pick(3, Trait::Status, "percent").unwrap_or(0)
        + pick(5, Trait::MoreStatus, "percent").unwrap_or(0);
    if chance > 100 {
        problems.push(format!("{at}: its status chance can reach {chance}%"));
    }
    problems
}

/// Whether `id` appears among its own prerequisites, however deep.
fn needs_itself(tree: &TreeDef, id: &SkillId) -> bool {
    let mut stack: Vec<&SkillId> = tree
        .skills
        .get(id)
        .map_or_else(Vec::new, |s| s.requires.keys().collect());
    let mut seen = std::collections::BTreeSet::new();
    while let Some(next) = stack.pop() {
        if next == id {
            return true;
        }
        if seen.insert(next)
            && let Some(skill) = tree.skills.get(next)
        {
            stack.extend(skill.requires.keys());
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_mastery_xp_counts_every_mastery_level_reached() {
        assert_eq!(total_mastery_xp(0, 7), 7);
        assert_eq!(
            total_mastery_xp(2, 1),
            mastery_xp_to_next(0) + mastery_xp_to_next(1) + 1
        );
    }

    fn option(pick: Trait, numbers: &[(&str, u32)]) -> LevelOption {
        LevelOption {
            pick,
            numbers: numbers.iter().map(|(n, v)| ((*n).to_owned(), *v)).collect(),
        }
    }

    fn technic(mp: u32, requires: &[(&str, u8)], at: [u8; 2], core: bool) -> SkillDef {
        SkillDef {
            kind: SkillKind::Technic,
            path: "combat".to_owned(),
            core,
            heals: false,
            passive: None,
            at,
            requires: requires
                .iter()
                .map(|(s, l)| (SkillId::new(*s), *l))
                .collect(),
            levels: vec![
                vec![option(Trait::Unlock, &[("power", 20), ("mp", mp)])],
                vec![option(Trait::Damage, &[("power", 10)])],
                vec![option(Trait::LessMp, &[("mp", mp / 5)])],
                vec![option(Trait::MoreDamage, &[("power", 20)])],
                vec![
                    option(Trait::MuchLessMp, &[("mp", 2 * (mp / 5))]),
                    option(Trait::MostDamage, &[("power", 30)]),
                ],
            ],
        }
    }

    fn tree(skills: Vec<(&str, SkillDef)>) -> TreeDef {
        TreeDef {
            paths: vec!["combat".to_owned()],
            skills: skills
                .into_iter()
                .map(|(id, s)| (SkillId::new(id), s))
                .collect(),
        }
    }

    #[test]
    fn levels_cost_1_1_2_2_3_and_passives_1_each() {
        assert_eq!(cost_to(SkillKind::Technic, 5), 9);
        assert_eq!(cost_to(SkillKind::Magic, 3), 4);
        assert_eq!(cost_to(SkillKind::Passive, 5), 5);
    }

    #[test]
    fn prerequisites_are_added_at_the_level_they_ask() {
        let tree = tree(vec![
            ("strike", technic(10, &[], [0, 0], false)),
            ("finisher", technic(20, &[("strike", 3)], [1, 0], true)),
        ]);

        let wanted = BTreeMap::from([(SkillId::new("finisher"), 5)]);
        let levels = with_prerequisites(&tree, &wanted);

        assert_eq!(levels[&SkillId::new("strike")], 3);
        assert_eq!(points_for(&tree, &levels), 9 + 4);
        assert_eq!(
            budget(&tree),
            Budget {
                learn_all: 4 + 1,
                max_cores: 13
            }
        );
    }

    #[test]
    fn reports_a_pattern_break_a_loop_and_mp_savings_off_the_rule() {
        let mut odd = technic(10, &[("loop", 1)], [0, 0], false);
        odd.levels[1] = vec![option(Trait::Hit, &[("hits", 1), ("mp", 5)])];
        odd.levels[2] = vec![option(Trait::LessMp, &[("mp", 4)])];
        let tree = tree(vec![
            ("odd", odd),
            ("loop", technic(10, &[("odd", 1)], [1, 0], false)),
        ]);

        let found = problems(&ClassId::new("warrior"), &tree);

        assert!(found.iter().any(|p| p.contains("level 2 cannot offer Hit")));
        assert!(found.iter().any(|p| p.contains("not a fifth of 10")));
        assert!(found.iter().any(|p| p.contains("needs itself")));
    }

    #[test]
    fn later_levels_multiply_the_step_and_chance_stops_at_100() {
        let mut odd = technic(10, &[], [0, 0], false);
        odd.levels[0] = vec![option(
            Trait::Unlock,
            &[("power", 20), ("mp", 10), ("percent", 80)],
        )];
        odd.levels[2].push(option(Trait::Status, &[("percent", 10)]));
        odd.levels[4] = vec![
            option(Trait::MoreStatus, &[("percent", 15)]),
            option(Trait::MostDamage, &[("power", 25)]),
        ];
        let tree = tree(vec![("odd", odd)]);

        let found = problems(&ClassId::new("warrior"), &tree);

        assert!(
            found
                .iter()
                .any(|p| p.contains("MoreStatus adds 15, not 2 × the 10"))
        );
        assert!(
            found
                .iter()
                .any(|p| p.contains("MostDamage adds 25, not 3 × the 10"))
        );
        assert!(found.iter().any(|p| p.contains("can reach 105%")));
    }

    fn strike_tree() -> TreeDef {
        tree(vec![
            ("strike", technic(10, &[], [0, 0], true)),
            ("cleave", technic(20, &[("strike", 2)], [0, 1], false)),
        ])
    }

    fn at(level: u8) -> HeroMastery {
        HeroMastery {
            level,
            ..HeroMastery::default()
        }
    }

    #[test]
    fn a_raise_needs_the_prerequisite_and_the_points_in_any_order() {
        let tree = strike_tree();
        let strike = SkillId::new("strike");
        let cleave = SkillId::new("cleave");

        let mut hero = at(1);
        assert_eq!(
            hero.raise(&tree, &cleave, 0),
            Err(RaiseError::Prerequisites)
        );
        hero.raise(&tree, &strike, 0).unwrap();
        assert_eq!(hero.raise(&tree, &strike, 0), Err(RaiseError::NoPoints));
        assert_eq!(hero.raise(&tree, &strike, 7), Err(RaiseError::NoSuchChoice));

        let mut rich = at(20);
        for _ in 0..4 {
            rich.raise(&tree, &strike, 0).unwrap();
        }
        rich.raise(&tree, &strike, 1).unwrap();
        assert_eq!(rich.raise(&tree, &strike, 0), Err(RaiseError::AtMax));
        assert_eq!(rich.level_of(&strike), 5);
        // Nothing else stands in the way: the strong skill comes right after.
        rich.raise(&tree, &cleave, 0).unwrap();
    }

    #[test]
    fn a_reset_gives_every_point_back() {
        let tree = strike_tree();
        let mut hero = at(10);
        hero.raise(&tree, &SkillId::new("strike"), 0).unwrap();
        let free = hero.free_points(&tree);

        hero.reset();

        assert!(hero.free_points(&tree) > free);
        assert_eq!(hero.spent(&tree), 0);
    }

    #[test]
    fn mastery_experience_raises_the_level_and_stops_at_the_cap() {
        let mut hero = HeroMastery::default();
        let gained = hero.gain_xp(mastery_xp_to_next(0) + mastery_xp_to_next(1));
        assert_eq!(gained, 2);
        assert_eq!(hero.level, 2);

        hero.gain_xp(u32::MAX);
        assert_eq!(hero.level, MAX_MASTERY);
        assert_eq!(hero.xp, 0);
    }

    #[test]
    fn the_choices_of_each_level_shape_the_action() {
        let skill = technic(10, &[], [0, 0], true);
        let template = engine::ActionDef {
            category: engine::ActionCategory::Technic,
            target: engine::TargetRule::SingleEnemy,
            mp_cost: 10,
            mp_per_target: false,
            duration_ticks: 12,
            effect: engine::Effect::PhysicalDamage {
                power: 20,
                element: None,
            },
            also: None,
            melee: true,
            hits: 1,
            secondary: None,
            shape: engine::Shape::default(),
        };

        let plain = skill_action(&template, &skill, &[0]);
        let raised = skill_action(&template, &skill, &[0, 0, 0, 0, 1]);

        assert_eq!(plain, template);
        assert_eq!(raised.mp_cost, 8, "level 3 took a fifth off");
        let engine::Effect::PhysicalDamage { power, .. } = raised.effect else {
            panic!("still a blow");
        };
        assert_eq!(power, 20 + 10 + 20 + 30);
    }

    #[test]
    fn a_charge_buff_saves_mp_at_levels_2_and_4_and_grows_at_3_and_5() {
        let mut skill = technic(10, &[], [0, 0], true);
        skill.levels = vec![
            vec![option(Trait::Unlock, &[("mp", 10), ("charges", 1)])],
            vec![option(Trait::LessMp, &[("mp", 2)])],
            vec![
                option(Trait::Effect, &[("charges", 1)]),
                option(Trait::Target, &[("mp", 4)]),
            ],
            vec![option(Trait::MuchLessMp, &[("mp", 4)])],
            vec![
                option(Trait::MoreEffect, &[("charges", 2)]),
                option(Trait::MoreTarget, &[("mp", 8)]),
            ],
        ];
        let template = engine::ActionDef {
            category: engine::ActionCategory::Magic,
            target: engine::TargetRule::SingleAlly,
            mp_cost: 10,
            mp_per_target: false,
            duration_ticks: 12,
            effect: engine::Effect::PhysicalDamage {
                power: 20,
                element: None,
            },
            also: None,
            melee: false,
            hits: 1,
            secondary: None,
            shape: engine::Shape::default(),
        };

        let third = skill_action(&template, &skill, &[0, 0, 1]);
        let fifth = skill_action(&template, &skill, &[0, 0, 1, 0, 1]);

        assert_eq!((third.shape.extra_targets, third.mp_cost), (1, 12));
        assert_eq!((fifth.shape.extra_targets, fifth.mp_cost), (3, 16));
        assert_eq!(level_problems("t", &skill), Vec::<String>::new());
    }
}
