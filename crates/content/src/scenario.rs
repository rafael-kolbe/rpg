//! Sandbox scenarios: a battle written out in full (an [`Encounter`]), or one
//! built from the campaign's own heroes and monsters, so a balance change
//! shows in the sandbox at once and the party's level can be chosen per run.

use std::collections::BTreeMap;
use std::path::Path;

use engine::{Encounter, ItemId, Opening};
use serde::Deserialize;
use world::{HeroId, HeroState, MonsterId, World};

use crate::{ContentError, read_json};

/// A test battle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scenario {
    /// Every combatant written in the file.
    Written(Encounter),
    /// Heroes and monsters of the campaign, by id.
    Campaign(CampaignBattle),
}

/// A battle of campaign heroes against campaign monsters (`{"campaign": …}`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CampaignBattle {
    /// The heroes, in order.
    pub party: Vec<Member>,
    /// The monsters, in order.
    pub enemies: Vec<MonsterId>,
    /// Items the party carries.
    #[serde(default)]
    pub inventory: BTreeMap<ItemId, u16>,
    /// How the battle opens.
    #[serde(default)]
    pub opening: Opening,
    /// Percent of their MP and attributes the monsters fight with: above
    /// 100 for a test against foes stronger than the campaign's.
    #[serde(default = "full_strength")]
    pub enemy_percent: u16,
    /// Percent of their HP, apart, to make a test fight last.
    #[serde(default = "full_strength")]
    pub enemy_hp_percent: u16,
}

fn full_strength() -> u16 {
    100
}

/// A hero of a [`CampaignBattle`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Member {
    /// Which hero.
    pub hero: HeroId,
    /// Level, unless the run asks for another.
    pub level: u8,
    /// A guest: fixed level, fights on its own.
    #[serde(default)]
    pub guest: bool,
    /// Mastery Tree raises on top of the hero's own start, in order, paid
    /// for free: a build to test.
    #[serde(default)]
    pub mastery: Vec<world::def::Raise>,
    /// Gear in place of the hero's own, slot by slot.
    #[serde(default)]
    pub gear: BTreeMap<world::def::Slot, world::EquipmentId>,
    /// Gambits in place of the class's (to make it use given skills).
    #[serde(default)]
    pub gambits: Option<Vec<engine::Gambit>>,
}

impl Member {
    /// A hero as the setup screen picks it: own start, own gear and class
    /// gambits.
    #[must_use]
    pub fn plain(hero: HeroId, level: u8, guest: bool) -> Self {
        Self {
            hero,
            level,
            guest,
            mastery: Vec::new(),
            gear: BTreeMap::new(),
            gambits: None,
        }
    }
}

impl CampaignBattle {
    /// A battle as the setup screen sets it up, monsters at full strength.
    #[must_use]
    pub fn plain(
        party: Vec<Member>,
        enemies: Vec<MonsterId>,
        inventory: BTreeMap<ItemId, u16>,
        opening: Opening,
    ) -> Self {
        Self {
            party,
            enemies,
            inventory,
            opening,
            enemy_percent: full_strength(),
            enemy_hp_percent: full_strength(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CampaignFile {
    campaign: CampaignBattle,
}

impl Scenario {
    /// The battle to run. `level`, when given, replaces the level of every
    /// hero who is not a guest (written scenarios ignore it).
    ///
    /// # Errors
    ///
    /// A message when a hero or monster does not exist in the world.
    pub fn encounter(&self, world: &World, level: Option<u8>) -> Result<Encounter, String> {
        let battle = match self {
            Self::Written(encounter) => return Ok(encounter.clone()),
            Self::Campaign(battle) => battle,
        };
        let mut party = Vec::new();
        for member in &battle.party {
            let level = match level {
                Some(level) if !member.guest => level,
                _ => member.level,
            };
            let mut state = HeroState::new(world, &member.hero, level.clamp(1, 99));
            state.guest = member.guest;
            for raise in &member.mastery {
                let level = state.mastery.level_of(&raise.skill);
                let options = world
                    .tree_of(&state)
                    .and_then(|tree| tree.skills.get(&raise.skill))
                    .and_then(|skill| skill.levels.get(usize::from(level)))
                    .map_or(0, Vec::len);
                if usize::from(raise.pick) >= options {
                    return Err(format!(
                        "`{}` cannot raise `{}` to level {} with option {}",
                        member.hero,
                        raise.skill,
                        level + 1,
                        raise.pick
                    ));
                }
                state
                    .mastery
                    .skills
                    .entry(raise.skill.clone())
                    .or_default()
                    .push(raise.pick);
            }
            state.gear.extend(member.gear.clone());
            state.heal(world);
            let mut setup = world
                .hero_setup(&state)
                .ok_or_else(|| format!("unknown hero `{}`", member.hero))?;
            if let Some(gambits) = &member.gambits {
                setup.ai = Some(engine::Ai::Gambits(gambits.clone()));
            }
            party.push(setup);
        }
        let enemies = battle
            .enemies
            .iter()
            .map(|id| {
                world
                    .monster_setup(id)
                    .map(|setup| strengthened(setup, battle.enemy_percent, battle.enemy_hp_percent))
                    .ok_or_else(|| format!("unknown monster `{id}`"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Encounter {
            opening: battle.opening,
            inventory: battle.inventory.clone(),
            forms: world.forms_for(&enemies),
            party,
            enemies,
        })
    }
}

/// A monster at `percent` of its MP and attributes and `hp_percent` of its
/// HP.
fn strengthened(
    mut setup: engine::CombatantSetup,
    percent: u16,
    hp_percent: u16,
) -> engine::CombatantSetup {
    let scaled = |value: u32, by: u16| {
        u32::try_from(u64::from(value) * u64::from(by) / 100).unwrap_or(u32::MAX)
    };
    let scale = |value: u32| scaled(value, percent);
    let scale_u16 = |value: u16| u16::try_from(scale(u32::from(value))).unwrap_or(u16::MAX);
    let stats = &mut setup.stats;
    stats.max_hp = scaled(stats.max_hp, hp_percent).max(1);
    stats.max_mp = scale_u16(stats.max_mp);
    let a = &mut stats.attributes;
    for value in [
        &mut a.strength,
        &mut a.dexterity,
        &mut a.agility,
        &mut a.vitality,
        &mut a.magic,
        &mut a.spirit,
        &mut a.luck,
    ] {
        *value = scale_u16(*value);
    }
    setup
}

/// Loads a sandbox scenario: a written [`Encounter`], or `{"campaign": …}`.
///
/// # Errors
///
/// [`ContentError`] when the file is missing or malformed.
pub fn load_scenario(path: &Path) -> Result<Scenario, ContentError> {
    let value: serde_json::Value = read_json(path)?;
    let parse = |source| ContentError::Parse {
        path: path.to_owned(),
        source,
    };
    if value.get("campaign").is_some() {
        let file: CampaignFile = serde_json::from_value(value).map_err(parse)?;
        Ok(Scenario::Campaign(file.campaign))
    } else {
        Ok(Scenario::Written(
            serde_json::from_value(value).map_err(parse)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Content;

    #[test]
    fn a_campaign_scenario_takes_the_chosen_level_except_for_guests() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = Content::load(&root.join("content")).unwrap();
        let world = content.load_world(&root.join("content")).unwrap();
        let scenario = load_scenario(&root.join("sandbox/ch1-sewer-1.json")).unwrap();

        let as_written = scenario.encounter(&world, None).unwrap();
        let at_twelve = scenario.encounter(&world, Some(12)).unwrap();

        let levels = |encounter: &Encounter| {
            encounter
                .party
                .iter()
                .map(|member| member.stats.level)
                .collect::<Vec<_>>()
        };
        assert_eq!(levels(&as_written), [6, 6, 20, 10]);
        assert_eq!(levels(&at_twelve), [12, 12, 20, 10]);
        assert!(at_twelve.party[2].guest);
    }
}
