//! The Mastery Tree of each class (`PLAN.md` §4, "Mastery Tree"): its
//! skills, their five levels and the choices each level offers, what each
//! needs before it, and what a build costs in Mastery points.
//!
//! The rules are written here; `content/world/trees.json` holds the trees.
//! Battles do not read the tree yet: the classes still learn by level until
//! all four of chapter 1 are designed.

use std::collections::BTreeMap;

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
    /// Where the tree diagram draws it: column, row.
    pub at: [u8; 2],
    /// Skills needed first, with the level each must reach (`1..=3`).
    #[serde(default)]
    pub requires: BTreeMap<SkillId, u8>,
    /// The five levels: what each offers to choose from.
    pub levels: Vec<Vec<LevelOption>>,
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
    /// One more target, for more MP (`mp`).
    Target,
    /// Level 3: one more blow in the same action, for more MP (`hits`,
    /// `mp`).
    Hit,
    /// Level 5: twice the level 3 blows and MP (`hits`, `mp`).
    MoreHits,
    /// A technic's critical chance (`percent`).
    Critical,
    /// A spell's echo chance (`percent`).
    Echo,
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
            Trait::Critical,
            Trait::Echo,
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

/// The five-level pattern: what each level offers, and MP savings that
/// never bring a skill below 40% of its cost.
fn level_problems(at: &str, skill: &SkillDef) -> Vec<String> {
    let mut problems = Vec::new();
    if skill.levels.len() != SKILL_LEVELS {
        problems.push(format!("{at}: has {} levels, not 5", skill.levels.len()));
        return problems;
    }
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
                allowed(index).contains(&option.pick)
                    && !(option.pick == Trait::Critical && kind != SkillKind::Technic)
                    && !(option.pick == Trait::Echo && kind != SkillKind::Magic)
            }
        };
        for option in options.iter().filter(|o| !fits(o)) {
            problems.push(format!(
                "{at}: level {level} cannot offer {:?}",
                option.pick
            ));
        }
    }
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
    if let Some(less) = pick(3, Trait::LessMp, "mp")
        && less != mp / 5
    {
        problems.push(format!("{at}: −MP takes off {less}, not a fifth of {mp}"));
    }
    // Level 4 doubles level 2's step and level 5 triples it (damage), or
    // doubles level 3's trait: one step a point on the damage line.
    let steps = [
        (2, Trait::Damage, 4, Trait::MoreDamage, "power", 2),
        (2, Trait::Damage, 5, Trait::MostDamage, "power", 3),
        (3, Trait::LessMp, 5, Trait::MuchLessMp, "mp", 2),
        (3, Trait::Status, 5, Trait::MoreStatus, "percent", 2),
        (3, Trait::Duration, 5, Trait::MoreDuration, "seconds", 2),
        (3, Trait::Critical, 5, Trait::Critical, "percent", 2),
        (3, Trait::Echo, 5, Trait::Echo, "percent", 2),
        (3, Trait::Hit, 5, Trait::MoreHits, "hits", 2),
        (3, Trait::Hit, 5, Trait::MoreHits, "mp", 2),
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
    if let (Some(single), Some(double)) = (effect(2, Trait::Effect), effect(4, Trait::MoreEffect)) {
        let doubled = double.numbers.len() == single.numbers.len()
            && single
                .numbers
                .iter()
                .all(|(name, &value)| double.number(name) == 2 * value);
        if !doubled {
            problems.push(format!("{at}: level 4 ++effect is not twice level 2's"));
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
        odd.levels[1] = vec![option(Trait::Target, &[("mp", 5)])];
        odd.levels[2] = vec![option(Trait::LessMp, &[("mp", 4)])];
        let tree = tree(vec![
            ("odd", odd),
            ("loop", technic(10, &[("odd", 1)], [1, 0], false)),
        ]);

        let found = problems(&ClassId::new("warrior"), &tree);

        assert!(
            found
                .iter()
                .any(|p| p.contains("level 2 cannot offer Target"))
        );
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
}
