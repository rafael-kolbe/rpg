//! Sandbox scenarios (feature `sandbox`): loaded and validated once at
//! startup, so a broken scenario stops the server instead of failing mid-test.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, bail};
use content::{CampaignBattle, Content, Member, Scenario, load_scenario};
use engine::{Battle, Encounter, PartyControl};
use protocol::{CustomBattle, CustomHero, SandboxList, SandboxMonster};
use world::World;

/// Content definitions plus every scenario in the sandbox directory.
#[derive(Debug)]
pub(crate) struct Sandbox {
    pub(crate) content: Content,
    /// By name: the file name without `.json`.
    pub(crate) scenarios: BTreeMap<String, Scenario>,
}

impl Sandbox {
    pub(crate) fn load(content_dir: &Path, sandbox_dir: &Path) -> anyhow::Result<Self> {
        let content = Content::load(content_dir)?;
        let world = content.load_world(content_dir)?;
        let mut scenarios = BTreeMap::new();

        let entries = fs::read_dir(sandbox_dir)
            .with_context(|| format!("cannot read {}", sandbox_dir.display()))?;
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                bail!("scenario file name is not UTF-8: {}", path.display());
            };
            let scenario = load_scenario(&path)?;
            let encounter = scenario
                .encounter(&world, None)
                .map_err(|error| anyhow::anyhow!("invalid scenario {}: {error}", path.display()))?;
            Battle::new(content.battle_setup(encounter), 0, PartyControl::Player)
                .with_context(|| format!("invalid scenario {}", path.display()))?;
            scenarios.insert(name.to_owned(), scenario);
        }

        Ok(Self { content, scenarios })
    }

    /// The scenarios, and the heroes, monsters and items a battle can be put
    /// together from.
    pub(crate) fn list(&self, world: &World) -> SandboxList {
        let campaign = self
            .scenarios
            .iter()
            .filter_map(|(name, scenario)| match scenario {
                Scenario::Campaign(battle) => Some((name.clone(), custom_of(battle))),
                Scenario::Written(_) => None,
            })
            .collect();
        SandboxList {
            scenarios: self.scenarios.keys().cloned().collect(),
            campaign,
            heroes: world.map.heroes.keys().cloned().collect(),
            monsters: world
                .map
                .monsters
                .iter()
                .map(|(id, monster)| SandboxMonster {
                    id: id.clone(),
                    level: monster.battle.stats.level,
                })
                .collect(),
            items: self.content.items.keys().cloned().collect(),
            max_per_side: u8::try_from(engine::MAX_PER_SIDE).unwrap_or(u8::MAX),
        }
    }
}

/// A campaign scenario as the setup screen shows it.
fn custom_of(battle: &CampaignBattle) -> CustomBattle {
    CustomBattle {
        party: battle
            .party
            .iter()
            .map(|member| CustomHero {
                hero: member.hero.clone(),
                level: member.level,
                guest: member.guest,
            })
            .collect(),
        enemies: battle.enemies.clone(),
        inventory: battle.inventory.clone(),
        opening: battle.opening,
    }
}

/// The battle a setup screen asked for.
///
/// # Errors
///
/// A message when a hero or monster does not exist.
pub(crate) fn custom_encounter(world: &World, battle: &CustomBattle) -> Result<Encounter, String> {
    let campaign = CampaignBattle::plain(
        battle
            .party
            .iter()
            .map(|hero| Member::plain(hero.hero.clone(), hero.level, hero.guest))
            .collect(),
        battle.enemies.clone(),
        battle.inventory.clone(),
        battle.opening,
    );
    Scenario::Campaign(campaign).encounter(world, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_the_repository_scenarios() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

        let sandbox = Sandbox::load(&root.join("content"), &root.join("sandbox")).unwrap();

        assert!(sandbox.scenarios.contains_key("battle-basic"));
    }

    #[test]
    fn the_wiki_lists_every_monster_and_where_it_is_met() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = Content::load(&root.join("content")).unwrap();
        let world = content.load_world(&root.join("content")).unwrap();

        let wiki = protocol::Wiki::of(&world);

        assert_eq!(wiki.monsters.len(), world.map.monsters.len());
        let harpy = wiki
            .monsters
            .iter()
            .find(|m| m.id.as_str() == "silver-harpy")
            .unwrap();
        assert_eq!(harpy.category, engine::MonsterRank::Boss);
        let goblin = wiki
            .monsters
            .iter()
            .find(|m| m.id.as_str() == "goblin")
            .unwrap();
        assert_eq!(
            goblin.category,
            engine::MonsterRank::Common,
            "Grosk's escort is no boss"
        );
        assert_eq!(
            harpy.found_in,
            vec![world::InstanceId::new("burrowood-ravines")]
        );
    }
    #[test]
    fn a_players_wiki_shows_only_what_the_account_knows_and_every_battle_rule() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = Content::load(&root.join("content")).unwrap();
        let world = content.load_world(&root.join("content")).unwrap();
        let mut known = world::Known::default();
        known.monsters.insert(world::MonsterId::new("goblin"));
        known.items.insert(engine::ItemId::new("health-potion"));

        let wiki = protocol::Wiki::known_to(&world, &known, &std::collections::BTreeSet::new());

        let monsters: Vec<_> = wiki.monsters.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(monsters, ["goblin"]);
        assert_eq!(wiki.items.len(), 1);
        assert_eq!(wiki.equipment, Vec::new());
        assert_eq!(wiki.instances, Vec::new());
        let goblin = &wiki.monsters[0];
        assert!(
            wiki.actions.iter().any(|a| a.id == goblin.attack),
            "its actions show"
        );
        assert!(
            wiki.actions
                .iter()
                .all(|a| a.known_by.iter().all(|m| m.as_str() == "goblin"))
        );
        assert_eq!(wiki.statuses.len(), engine::StatusKind::ALL.len());
    }
}
