//! The wiki's damage calculator (`POST /api/wiki/damage`): a hero of a
//! class at a level, with its attributes, gear and Mastery build, against a
//! monster. Each step of the blow ([`engine::explain_against`], the battle's
//! own numbers without the rolls), what the monster's attacks do back, and
//! the blow against every monster.

use std::collections::BTreeMap;

use engine::{ActionId, Attributes, BlowSteps, Side};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use world::def::Slot;
use world::mastery::{MASTERY_POINTS, points_for};
use world::progression::{auto_attributes, raise_cost, story_points};
use world::{ClassId, EquipmentId, HeroState, MonsterId, SkillId, World};

/// Highest level a hero reaches.
const TOP_LEVEL: u8 = 99;

/// What to calculate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct DamageQuery {
    /// The hero's class.
    pub class: ClassId,
    /// The level the build is at (`1..=99`).
    pub level: u8,
    /// The attributes, placed by hand at `level`; `None` for the class's own
    /// growth (its curve plus the story's points).
    pub attributes: Option<Attributes>,
    /// What the hero wears.
    pub gear: BTreeMap<Slot, EquipmentId>,
    /// The Mastery build: each skill learned and the option chosen at each
    /// level it reached (its passives count too).
    pub skills: BTreeMap<SkillId, Vec<u8>>,
    /// The skill used; `None` for the basic attack.
    pub action: Option<ActionId>,
    /// The monster struck; `None` for a plain target (no Defense, no
    /// element, medium size).
    pub monster: Option<MonsterId>,
}

/// The build at the chosen level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct DamageBuild {
    /// The attributes used.
    pub attributes: Attributes,
    /// What the class gives on its own at this level: the least each
    /// attribute can be.
    pub base: Attributes,
    /// Points to place at this level: what the class's own distribution
    /// costs at this level's prices.
    pub points: u32,
    /// Points not yet placed (below 0: more than the level gives).
    pub points_left: i32,
    /// The Attack of a blow (close or from afar, as the class attacks).
    pub attack: u32,
    /// The Attack of a spell.
    pub magic_attack: u32,
    /// Max HP.
    pub max_hp: u32,
    /// Defense.
    pub defense: u16,
    /// Magic Defense.
    pub magic_defense: u16,
    /// Mastery points the build spends.
    pub mastery_spent: u32,
    /// Mastery points a character ends with.
    pub mastery_points: u32,
}

/// One of the monster's attacks against the hero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct TakenBlow {
    /// The monster's action.
    pub action: ActionId,
    /// Its steps.
    pub steps: BlowSteps,
}

/// The hero's blow against one monster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct BlowOnMonster {
    /// The monster.
    pub monster: MonsterId,
    /// Its max HP.
    pub hp: u32,
    /// The blow's steps.
    pub steps: BlowSteps,
}

/// Why nothing could be calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DamageProblem {
    /// No hero of that class, or no such monster.
    Unknown,
    /// The skill is not learned, or does not fit the gear (a weapon kind, a
    /// shield).
    SkillDoesNotFit,
    /// The action deals no damage.
    NoDamage,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct DamageReport {
    /// The build at the chosen level.
    pub build: Option<DamageBuild>,
    /// The blow against the chosen monster (or the plain target), step by
    /// step.
    pub blow: Option<BlowSteps>,
    /// The chosen monster's HP.
    pub monster_hp: Option<u32>,
    /// What the chosen monster's attacks do to the hero.
    pub taken: Vec<TakenBlow>,
    /// The blow against every monster.
    pub against: Vec<BlowOnMonster>,
    /// Why there is no blow, if so.
    pub problem: Option<DamageProblem>,
}

impl DamageReport {
    /// The damage `query` asks for.
    #[must_use]
    pub fn of(world: &World, query: &DamageQuery) -> Self {
        let unknown = Self {
            build: None,
            blow: None,
            monster_hp: None,
            taken: Vec::new(),
            against: Vec::new(),
            problem: Some(DamageProblem::Unknown),
        };
        let chosen = match &query.monster {
            Some(id) => world.monster_setup(id),
            None => plain_target(world),
        };
        let (Some(class), Some(tree), Some(hero), Some(chosen)) = (
            world.map.classes.get(&query.class),
            world.map.trees.get(&query.class),
            world
                .map
                .heroes
                .iter()
                .find(|(_, def)| def.class == query.class)
                .map(|(id, _)| id.clone()),
            chosen,
        ) else {
            return unknown;
        };
        let level = query.level.clamp(1, TOP_LEVEL);
        let mut state = HeroState::new(world, &hero, level);
        state.gear.clone_from(&query.gear);
        state.mastery.skills.clone_from(&query.skills);
        let Some(mut setup) = world.hero_setup(&state) else {
            return unknown;
        };
        if let Some(attributes) = query.attributes {
            setup.stats.attributes = attributes;
        }
        let build = build_of(world, class, tree, level, query, &setup);
        let def = match &query.action {
            None => world.actions.get(&setup.attack).cloned(),
            Some(action) => world.hero_skills(&state).remove(action),
        };
        let taken = query
            .monster
            .as_ref()
            .map_or_else(Vec::new, |_| taken_by(world, &chosen, &setup));
        let Some(def) = def else {
            return Self {
                build: Some(build),
                blow: None,
                monster_hp: query.monster.is_some().then_some(chosen.stats.max_hp),
                taken,
                against: Vec::new(),
                problem: Some(DamageProblem::SkillDoesNotFit),
            };
        };
        let blow = engine::explain_against(&setup, Side::Party, &def, &chosen);
        let against = world
            .map
            .monsters
            .iter()
            .filter_map(|(id, monster)| {
                Some(BlowOnMonster {
                    monster: id.clone(),
                    hp: monster.battle.stats.max_hp,
                    steps: engine::explain_against(&setup, Side::Party, &def, &monster.battle)?,
                })
            })
            .collect();
        Self {
            build: Some(build),
            problem: blow.is_none().then_some(DamageProblem::NoDamage),
            blow,
            monster_hp: query.monster.is_some().then_some(chosen.stats.max_hp),
            taken,
            against,
        }
    }
}

/// The hero's numbers at `level` (`setup`, with any hand-placed
/// attributes), and what its attributes and Mastery build cost.
fn build_of(
    world: &World,
    class: &world::def::ClassDef,
    tree: &world::mastery::TreeDef,
    level: u8,
    query: &DamageQuery,
    setup: &engine::CombatantSetup,
) -> DamageBuild {
    let base = attributes_of(auto_attributes(class, level));
    let story = story_points(class, level);
    let grown = attributes_of(std::array::from_fn(|i| {
        auto_attributes(class, level)[i] + story[i]
    }));
    // What the class's own distribution would cost at this level's prices:
    // the budget a hand-placed build shares with it.
    let points = cost(&base, &grown);
    let attributes = query.attributes.unwrap_or(grown);
    let ranged = world
        .actions
        .get(&setup.attack)
        .is_some_and(|attack| !attack.melee);
    let levels = query
        .skills
        .iter()
        .map(|(skill, picks)| (skill.clone(), u8::try_from(picks.len()).unwrap_or(u8::MAX)))
        .collect();
    DamageBuild {
        attributes,
        base,
        points,
        points_left: i32::try_from(i64::from(points) - i64::from(cost(&base, &attributes)))
            .unwrap_or(i32::MIN),
        attack: setup.stats.attack(!ranged),
        magic_attack: setup.stats.magic_attack(),
        max_hp: setup.stats.max_hp,
        defense: setup.stats.defense(),
        magic_defense: setup.stats.magic_defense(),
        mastery_spent: points_for(tree, &levels),
        mastery_points: MASTERY_POINTS,
    }
}

/// What each of `monster`'s damaging actions (its attack first) does to
/// `hero`.
fn taken_by(
    world: &World,
    monster: &engine::CombatantSetup,
    hero: &engine::CombatantSetup,
) -> Vec<TakenBlow> {
    let mut seen = Vec::new();
    std::iter::once(&monster.attack)
        .chain(&monster.actions)
        .filter(|id| {
            let new = !seen.contains(*id);
            seen.push((*id).clone());
            new
        })
        .filter_map(|id| {
            let def = world.actions.get(id)?;
            Some(TakenBlow {
                action: id.clone(),
                steps: engine::explain_against(monster, Side::Enemies, def, hero)?,
            })
        })
        .collect()
}

/// A target that changes nothing: no Defense, no element, no immunity,
/// medium size, no evasion.
fn plain_target(world: &World) -> Option<engine::CombatantSetup> {
    let mut target = world.map.monsters.values().next()?.battle.clone();
    target.stats.attributes = attributes_of([0; 7]);
    target.stats.equipment = engine::Equipment::default();
    target.element = engine::Attunement::default();
    target.immune_to.clear();
    target.status_immunities.clear();
    target.size = engine::Size::Medium;
    target.passives.clear();
    Some(target)
}

/// The seven values, in attribute order (`world::def::Targets`' order).
fn attributes_of(v: [u16; 7]) -> Attributes {
    Attributes {
        strength: v[0],
        dexterity: v[1],
        agility: v[2],
        vitality: v[3],
        magic: v[4],
        spirit: v[5],
        luck: v[6],
    }
}

fn values_of(a: &Attributes) -> [u16; 7] {
    [
        a.strength,
        a.dexterity,
        a.agility,
        a.vitality,
        a.magic,
        a.spirit,
        a.luck,
    ]
}

/// Points it takes to raise `base` to `to`, attribute by attribute (nothing
/// for one left below its base).
fn cost(base: &Attributes, to: &Attributes) -> u32 {
    values_of(base)
        .iter()
        .zip(values_of(to))
        .map(|(&from, to)| (from..to).map(raise_cost).sum::<u32>())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> DamageQuery {
        DamageQuery {
            class: ClassId::new("warrior"),
            level: 16,
            attributes: None,
            gear: BTreeMap::from([(Slot::RightHand, EquipmentId::new("steel-greatsword"))]),
            skills: BTreeMap::new(),
            action: None,
            monster: Some(MonsterId::new("river-crocodile")),
        }
    }

    /// The game's own content.
    fn world() -> World {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = content::Content::load(&root).unwrap();
        content.load_world(&root).unwrap()
    }

    #[test]
    fn the_blow_comes_step_by_step_with_the_monster_s_attacks_and_every_monster() {
        let world = world();
        let answer = DamageReport::of(&world, &query());
        assert_eq!(answer.problem, None);
        let blow = answer.blow.unwrap();
        assert!(blow.physical && blow.min > 0 && blow.min <= blow.max);
        assert!(blow.defense > 0, "a crocodile has Defense");
        assert_ne!(answer.taken.len(), 0);
        assert_eq!(answer.against.len(), world.map.monsters.len());
        let build = answer.build.unwrap();
        assert!(build.points_left >= 0);
        assert_eq!(build.mastery_spent, 0);
    }

    #[test]
    fn without_a_monster_a_plain_target_takes_more_and_strikes_nothing_back() {
        let world = world();
        let against = DamageReport::of(
            &world,
            &DamageQuery {
                monster: Some(MonsterId::new("stonecrab")),
                ..query()
            },
        );
        let plain = DamageReport::of(
            &world,
            &DamageQuery {
                monster: None,
                ..query()
            },
        );
        assert_eq!(plain.monster_hp, None);
        assert_eq!(plain.taken, Vec::new());
        assert!(plain.blow.unwrap().max > against.blow.unwrap().max);
    }

    #[test]
    fn a_learned_skill_hits_harder_and_its_levels_spend_mastery_points() {
        let world = world();
        let basic = DamageReport::of(&world, &query()).blow.unwrap();
        let heavy = DamageReport::of(
            &world,
            &DamageQuery {
                skills: BTreeMap::from([(SkillId::new("heavy-strike"), vec![0, 0, 0])]),
                action: Some(ActionId::new("heavy-strike")),
                ..query()
            },
        );
        assert!(heavy.blow.unwrap().max > basic.max);
        assert_eq!(heavy.build.unwrap().mastery_spent, 1 + 1 + 2);
    }

    #[test]
    fn hand_placed_attributes_spend_the_level_s_points() {
        let world = world();
        let auto = DamageReport::of(&world, &query()).build.unwrap();
        let mut strong = auto.base;
        strong.strength = 255;
        let placed = DamageReport::of(
            &world,
            &DamageQuery {
                attributes: Some(strong),
                ..query()
            },
        )
        .build
        .unwrap();
        assert!(
            placed.points_left < 0,
            "255 Strength costs more than level 16 gives"
        );
        assert!(placed.attack > auto.attack);
    }

    #[test]
    fn a_skill_not_learned_or_the_gear_does_not_allow_is_a_problem() {
        let world = world();
        let unlearned = DamageReport::of(
            &world,
            &DamageQuery {
                action: Some(ActionId::new("heavy-strike")),
                ..query()
            },
        );
        assert_eq!(unlearned.problem, Some(DamageProblem::SkillDoesNotFit));
        let no_shield = DamageReport::of(
            &world,
            &DamageQuery {
                skills: BTreeMap::from([(SkillId::new("shield-bash"), vec![0])]),
                action: Some(ActionId::new("shield-bash")),
                ..query()
            },
        );
        assert_eq!(no_shield.problem, Some(DamageProblem::SkillDoesNotFit));
    }
}
