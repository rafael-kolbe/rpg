//! The wiki's damage calculator (`POST /api/wiki/damage`): what a hero of a
//! class, at a level, with its attributes, gear and a skill, deals to a
//! monster, and the curve of it from level 1 to 99. The numbers are the
//! battle's own: [`engine::preview_against`], the preview a battle shows over
//! an analyzed foe (no critical, no roll).

use std::collections::BTreeMap;

use engine::{ActionId, Attributes, Preview};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use world::def::Slot;
use world::mastery::Trait;
use world::progression::{auto_attributes, raise_cost, story_points};
use world::{ClassId, EquipmentId, HeroState, MonsterId, SkillId, World};

/// Highest level the curve reaches.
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
    /// The skill used; `None` for the basic attack.
    pub action: Option<ActionId>,
    /// The skill's level (`1..=5`), each level taking its damage option.
    pub skill_level: u8,
    /// The monster struck; `None` for a plain target (no Defense, no
    /// element, medium size).
    pub monster: Option<MonsterId>,
}

/// The damage at one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct DamagePoint {
    /// The level.
    pub level: u8,
    /// Lowest roll.
    pub min: u32,
    /// Highest roll.
    pub max: u32,
    /// Chance to hit, for a blow the monster can dodge.
    pub hit_percent: Option<u8>,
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
    /// The damage.
    pub damage: Option<DamagePoint>,
}

/// Why nothing could be calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DamageProblem {
    /// No hero of that class, or no such monster.
    Unknown,
    /// The skill does not fit the gear (a weapon kind, a shield).
    SkillDoesNotFit,
    /// The action deals no damage.
    NoDamage,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct DamageCurve {
    /// The damage at every level from 1 to 99, the class growing on its own.
    pub curve: Vec<DamagePoint>,
    /// The build at the chosen level.
    pub build: Option<DamageBuild>,
    /// The monster's HP, when one is chosen.
    pub monster_hp: Option<u32>,
    /// Why there is nothing, if so.
    pub problem: Option<DamageProblem>,
}

impl DamageCurve {
    /// The damage `query` asks for.
    #[must_use]
    pub fn of(world: &World, query: &DamageQuery) -> Self {
        let empty = |problem| Self {
            curve: Vec::new(),
            build: None,
            monster_hp: None,
            problem: Some(problem),
        };
        let monster = match &query.monster {
            Some(id) => world.monster_setup(id),
            None => plain_target(world),
        };
        let (Some(class), Some(hero), Some(monster)) = (
            world.map.classes.get(&query.class),
            world
                .map
                .heroes
                .iter()
                .find(|(_, def)| def.class == query.class)
                .map(|(id, _)| id.clone()),
            monster,
        ) else {
            return empty(DamageProblem::Unknown);
        };
        let level = query.level.clamp(1, TOP_LEVEL);
        let at = |level: u8, attributes| hero_blow(world, &hero, query, level, attributes);
        let point = |level: u8, attributes: Option<Attributes>| {
            let (setup, def) = at(level, attributes)?;
            Some(damage_of(level, &setup, &def, &monster))
        };
        let curve: Vec<DamagePoint> = (1..=TOP_LEVEL)
            .filter_map(|level| point(level, None)?.ok())
            .collect();
        let Some((setup, _)) = at(level, query.attributes) else {
            return empty(DamageProblem::SkillDoesNotFit);
        };
        let damage = point(level, query.attributes).and_then(Result::ok);
        let problem = match point(level, query.attributes) {
            None => Some(DamageProblem::SkillDoesNotFit),
            Some(Err(problem)) => Some(problem),
            Some(Ok(_)) => None,
        };
        let base = attributes_of(auto_attributes(class, level));
        let story = story_points(class, level);
        let grown = attributes_of(std::array::from_fn(|i| {
            auto_attributes(class, level)[i] + story[i]
        }));
        // What the class's own distribution would cost at this level's
        // prices: the budget a hand-placed build shares with it.
        let points = cost(&base, &grown);
        let ranged = world
            .actions
            .get(&setup.attack)
            .is_some_and(|attack| !attack.melee);
        let attributes = query.attributes.unwrap_or(grown);
        Self {
            curve,
            build: Some(DamageBuild {
                attributes,
                base,
                points,
                points_left: i32::try_from(i64::from(points) - i64::from(cost(&base, &attributes)))
                    .unwrap_or(i32::MIN),
                attack: setup.stats.attack(!ranged),
                magic_attack: setup.stats.magic_attack(),
                damage,
            }),
            monster_hp: query.monster.is_some().then_some(monster.stats.max_hp),
            problem,
        }
    }
}

/// A hero of the class at `level`, wearing the query's gear and knowing its
/// skill at the asked level (`attributes` placed by hand, if any), and the
/// action it strikes with; `None` when the skill does not fit the gear.
fn hero_blow(
    world: &World,
    hero: &world::HeroId,
    query: &DamageQuery,
    level: u8,
    attributes: Option<Attributes>,
) -> Option<(engine::CombatantSetup, engine::ActionDef)> {
    let mut state = HeroState::new(world, hero, level);
    state.gear.clone_from(&query.gear);
    state.mastery.skills.clear();
    if let Some(action) = &query.action {
        let skill = SkillId::new(action.as_str());
        let picks = world
            .tree_of(&state)
            .and_then(|tree| tree.skills.get(&skill))
            .map_or_else(Vec::new, |def| damage_picks(def, query.skill_level));
        state.mastery.skills.insert(skill, picks);
    }
    let mut setup = world.hero_setup(&state)?;
    if let Some(attributes) = attributes {
        setup.stats.attributes = attributes;
    }
    let def = match &query.action {
        None => world.actions.get(&setup.attack)?.clone(),
        Some(action) => world.hero_skills(&state).remove(action)?,
    };
    Some((setup, def))
}

/// The options taken up to `skill_level`: the damage one where a level
/// offers it, else the first.
fn damage_picks(skill: &world::mastery::SkillDef, skill_level: u8) -> Vec<u8> {
    skill
        .levels
        .iter()
        .take(usize::from(skill_level.clamp(1, 5)))
        .map(|options| {
            let damage = options.iter().position(|o| {
                matches!(
                    o.pick,
                    Trait::Damage | Trait::MoreDamage | Trait::MostDamage
                )
            });
            u8::try_from(damage.unwrap_or(0)).unwrap_or(0)
        })
        .collect()
}

/// The damage `def` from `setup` does to `monster` at `level`.
fn damage_of(
    level: u8,
    setup: &engine::CombatantSetup,
    def: &engine::ActionDef,
    monster: &engine::CombatantSetup,
) -> Result<DamagePoint, DamageProblem> {
    match engine::preview_against(setup, def, monster) {
        Some(Preview::Damage {
            min,
            max,
            hit_percent,
        }) => Ok(DamagePoint {
            level,
            min,
            max,
            hit_percent,
        }),
        _ => Err(DamageProblem::NoDamage),
    }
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
            action: None,
            skill_level: 1,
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
    fn the_curve_runs_from_level_1_to_99_and_grows() {
        let answer = DamageCurve::of(&world(), &query());
        assert_eq!(answer.problem, None);
        assert_eq!(answer.curve.len(), 99);
        assert!(answer.curve[98].max > answer.curve[0].max * 3);
        let build = answer.build.unwrap();
        assert_eq!(build.damage.unwrap().level, 16);
        assert!(build.points_left >= 0);
    }

    #[test]
    fn without_a_monster_a_plain_target_takes_more() {
        let world = world();
        // A medium monster, like the plain target, with some Defense.
        let against = DamageCurve::of(
            &world,
            &DamageQuery {
                monster: Some(MonsterId::new("stonecrab")),
                ..query()
            },
        );
        let plain = DamageCurve::of(
            &world,
            &DamageQuery {
                monster: None,
                ..query()
            },
        );
        assert_eq!(plain.monster_hp, None);
        assert!(plain.curve[15].max > against.curve[15].max);
    }

    #[test]
    fn a_skill_hits_harder_than_the_basic_attack() {
        let world = world();
        let basic = DamageCurve::of(&world, &query())
            .build
            .unwrap()
            .damage
            .unwrap();
        let heavy = DamageQuery {
            action: Some(ActionId::new("heavy-strike")),
            ..query()
        };
        let strike = DamageCurve::of(&world, &heavy)
            .build
            .unwrap()
            .damage
            .unwrap();
        assert!(strike.max > basic.max, "{strike:?} vs {basic:?}");
    }

    #[test]
    fn hand_placed_attributes_spend_the_level_s_points() {
        let world = world();
        let auto = DamageCurve::of(&world, &query()).build.unwrap();
        let mut strong = auto.base;
        strong.strength = 255;
        let placed = DamageCurve::of(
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
    fn a_skill_the_gear_does_not_allow_is_a_problem() {
        let answer = DamageCurve::of(
            &world(),
            &DamageQuery {
                action: Some(ActionId::new("shield-bash")),
                ..query()
            },
        );
        assert_eq!(answer.problem, Some(DamageProblem::SkillDoesNotFit));
    }
}
