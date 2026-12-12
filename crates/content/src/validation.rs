//! Repository-wide content validation, run by `make check`.
//!
//! Catches what the type system cannot: ids that break the naming rule,
//! scenarios the engine would reject, and names missing from a locale.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use engine::{ActionCategory, ActionDef, Battle, Effect, ItemId, PartyControl, TargetRule};
use fluent_syntax::ast::Entry;

use utils::text::is_kebab_case;

use crate::{Content, Scenario, load_scenario};

/// What a successful check covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// Actions checked.
    pub actions: usize,
    /// Items checked.
    pub items: usize,
    /// Sandbox scenarios checked.
    pub scenarios: usize,
    /// World instances checked.
    pub instances: usize,
    /// Monster kinds checked.
    pub monsters: usize,
    /// Locales checked.
    pub locales: usize,
}

/// Checks the content, the sandbox scenarios and their translations under the
/// repository `root`.
///
/// # Errors
///
/// Every problem found, one line each.
pub fn check(root: &Path) -> Result<Summary, Vec<String>> {
    let mut problems = Vec::new();

    let content = match Content::load(&root.join("content")) {
        Ok(content) => content,
        Err(error) => return Err(vec![error.to_string()]),
    };
    let locales = match load_locales(&root.join("locales")) {
        Ok(locales) => locales,
        Err(error) => return Err(vec![error]),
    };

    let mut needed: BTreeSet<String> = BTreeSet::new();
    for id in content.actions.keys() {
        check_id("action", id.as_str(), &mut problems);
        needed.insert(format!("action-{id}"));
        needed.insert(format!("action-{id}.description"));
    }
    for id in content.items.keys() {
        check_id("item", id.as_str(), &mut problems);
        needed.insert(format!("item-{id}"));
    }

    let world = match content.load_world(&root.join("content")) {
        Ok(world) => Some(world),
        Err(error) => {
            problems.push(error.to_string());
            None
        }
    };
    check_menu(&content, &mut problems);
    for (id, def) in &content.actions {
        if !pays_its_way(def) {
            problems.push(format!(
                "actions.json: `{id}` is a {:?} action and must cost MP",
                def.category
            ));
        }
    }
    check_item_cures(&content, &mut problems);
    if let Some(world) = &world {
        check_world_ids(world, &mut problems);
        check_learned_in_menu(world, &mut problems);
        problems.extend(world::validate::problems(world));
        needed.extend(world::validate::message_ids(world));
        check_music(world, &root.join("web/public/music"), &mut problems);
    }

    let scenarios = scenario_files(&root.join("sandbox"), &mut problems);
    for path in &scenarios {
        let name = path.display();
        let scenario = match load_scenario(path) {
            Ok(scenario) => scenario,
            Err(error) => {
                problems.push(error.to_string());
                continue;
            }
        };
        let encounter = match (&scenario, &world) {
            (Scenario::Written(encounter), _) => encounter.clone(),
            (Scenario::Campaign(_), Some(world)) => match scenario.encounter(world, None) {
                Ok(encounter) => encounter,
                Err(error) => {
                    problems.push(format!("{name}: {error}"));
                    continue;
                }
            },
            // The world failed to load; that problem is already reported.
            (Scenario::Campaign(_), None) => continue,
        };
        for member in encounter.party.iter().chain(&encounter.enemies) {
            needed.insert(member.name.clone());
        }
        let party_has_ai = encounter.party.iter().all(|member| member.ai.is_some());
        let controls: &[PartyControl] = if party_has_ai {
            &[PartyControl::Player, PartyControl::Ai]
        } else {
            &[PartyControl::Player]
        };
        for &control in controls {
            if let Err(error) = Battle::new(content.battle_setup(encounter.clone()), 0, control) {
                problems.push(format!("{name}: {error}"));
            }
        }
    }

    for (locale, ids) in &locales {
        for id in needed.difference(ids) {
            problems.push(format!("locales/{locale}: missing message `{id}`"));
        }
    }

    if problems.is_empty() {
        Ok(Summary {
            actions: content.actions.len(),
            items: content.items.len(),
            scenarios: scenarios.len(),
            instances: world.as_ref().map_or(0, |w| w.map.instances.len()),
            monsters: world.as_ref().map_or(0, |w| w.map.monsters.len()),
            locales: locales.len(),
        })
    } else {
        Err(problems)
    }
}

/// The battle menus list each spell, technic and item once, each in its
/// own menu, and leave out nothing a hero or the bag can hold: every
/// item, and every spell and technic a class learns.
fn check_menu(content: &Content, problems: &mut Vec<String>) {
    let menu = &content.menu;
    let mut listed = BTreeSet::new();
    for (list, category) in [
        (&menu.magic, ActionCategory::Magic),
        (&menu.technic, ActionCategory::Technic),
    ] {
        for id in list {
            if !listed.insert(id.as_str()) {
                problems.push(format!("menus.json: `{id}` is listed twice"));
            }
            match content.actions.get(id) {
                Some(def) if def.category == category => {}
                Some(_) => {
                    problems.push(format!("menus.json: `{id}` is not a {category:?} action"));
                }
                None => problems.push(format!("menus.json: unknown action `{id}`")),
            }
        }
    }
    let items: BTreeSet<&ItemId> = menu.items.iter().collect();
    if items.len() != menu.items.len() {
        problems.push("menus.json: an item is listed twice".to_owned());
    }
    for id in &menu.items {
        if !content.items.contains_key(id) {
            problems.push(format!("menus.json: unknown item `{id}`"));
        }
    }
    for id in content.items.keys().filter(|id| !items.contains(id)) {
        problems.push(format!("menus.json: item `{id}` is missing"));
    }
}

/// Every item cures one status at most ([`statuses_cured`]).
fn check_item_cures(content: &Content, problems: &mut Vec<String>) {
    for (id, item) in &content.items {
        if content
            .actions
            .get(&item.action)
            .is_some_and(|def| statuses_cured(def) > 1)
        {
            problems.push(format!(
                "items.json: `{id}` cures more than one status (one each, for now)"
            ));
        }
    }
}

/// How many statuses an action cures, its second effect included: an item
/// cures one at most (the ones that cure more are to be rare drops).
fn statuses_cured(def: &ActionDef) -> usize {
    std::iter::once(&def.effect)
        .chain(def.also.as_deref())
        .map(|effect| match effect {
            Effect::RemoveStatus { statuses } => statuses.len(),
            _ => 0,
        })
        .sum()
}

/// Every technic and spell costs MP, a hero's or a monster's. Free by
/// rule: Identify on one foe (every class has it) and fleeing (a monster's
/// way out, or a story event).
fn pays_its_way(def: &ActionDef) -> bool {
    let spends = matches!(
        def.category,
        ActionCategory::Magic | ActionCategory::Technic
    );
    let free_by_rule = matches!(
        (&def.effect, def.target),
        (Effect::Identify, TargetRule::SingleEnemy) | (Effect::Flee, _)
    );
    !spends || free_by_rule || def.mp_cost > 0
}

/// Every spell and technic a hero can have has its place in the menus: the
/// active skills of every tree (each an action of its own id), and what a
/// class knows outside a tree.
fn check_learned_in_menu(world: &world::World, problems: &mut Vec<String>) {
    let menu = &world.menu;
    let listed =
        |action: &engine::ActionId| menu.magic.contains(action) || menu.technic.contains(action);
    for (class, tree) in &world.map.trees {
        for (id, skill) in &tree.skills {
            if skill.kind == world::mastery::SkillKind::Passive {
                continue;
            }
            let action = engine::ActionId::new(id.as_str());
            if !world.actions.contains_key(&action) {
                problems.push(format!(
                    "actions.json: skill `{id}` of class `{class}` has no action"
                ));
            } else if !listed(&action) {
                problems.push(format!(
                    "menus.json: `{id}` (a skill of class `{class}`) is missing"
                ));
            }
        }
    }
    for (hero, def) in &world.map.heroes {
        for action in &def.guest_skills {
            if !listed(action) {
                problems.push(format!(
                    "menus.json: `{action}` (a guest skill of `{hero}`) is missing"
                ));
            }
        }
    }
}

/// Every id of the world follows the content id rule.
fn check_world_ids(world: &world::World, problems: &mut Vec<String>) {
    let map = &world.map;
    let ids = map
        .regions
        .iter()
        .map(|id| ("region", id.as_str()))
        .chain(map.instances.keys().map(|id| ("instance", id.as_str())))
        .chain(map.classes.keys().map(|id| ("class", id.as_str())))
        .chain(map.heroes.keys().map(|id| ("hero", id.as_str())))
        .chain(map.monsters.keys().map(|id| ("monster", id.as_str())))
        .chain(map.dialogues.keys().map(|id| ("dialogue", id.as_str())))
        .chain(map.shops.keys().map(|id| ("shop", id.as_str())))
        .chain(map.equipment.keys().map(|id| ("equipment", id.as_str())))
        .chain(
            map.instances
                .values()
                .flat_map(|instance| instance.nodes.keys())
                .map(|id| ("node", id.as_str())),
        );
    for (kind, id) in ids {
        check_id(kind, id, problems);
    }
}

/// Content ids are lowercase kebab-case: `iron-sword`, `forest-wolf`.
fn check_id(kind: &str, id: &str, problems: &mut Vec<String>) {
    if !is_kebab_case(id) {
        problems.push(format!("{kind} id `{id}` is not lowercase kebab-case"));
    }
}

fn scenario_files(dir: &Path, problems: &mut Vec<String>) -> Vec<std::path::PathBuf> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            problems.push(format!("cannot read {}: {error}", dir.display()));
            return Vec::new();
        }
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    files
}

/// Message ids defined by each locale directory.
/// Every piece of music the world plays has its file and its loop points
/// in the client.
fn check_music(world: &world::World, dir: &Path, problems: &mut Vec<String>) {
    for id in world::validate::music_ids(world) {
        check_id("music", id.as_str(), problems);
        for file in [format!("{id}.ogg"), format!("{id}.json")] {
            if !dir.join(&file).is_file() {
                problems.push(format!("music `{id}`: no web/public/music/{file}"));
            }
        }
    }
}

fn load_locales(dir: &Path) -> Result<Vec<(String, BTreeSet<String>)>, String> {
    let read = |path: &Path| {
        fs::read_dir(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };

    let mut locales = Vec::new();
    for entry in read(dir)?.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let mut ids = BTreeSet::new();
        for file in read(&path)?.filter_map(Result::ok).map(|e| e.path()) {
            if file.extension().is_none_or(|ext| ext != "ftl") {
                continue;
            }
            let source = fs::read_to_string(&file)
                .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
            let resource =
                fluent_syntax::parser::parse(source.as_str()).map_err(|(_, errors)| {
                    format!("{}: {} syntax error(s)", file.display(), errors.len())
                })?;
            for entry in resource.body {
                if let Entry::Message(message) = entry {
                    for attribute in &message.attributes {
                        ids.insert(format!("{}.{}", message.id.name, attribute.id.name));
                    }
                    ids.insert(message.id.name.to_owned());
                }
            }
        }
        let locale = entry.file_name().to_string_lossy().into_owned();
        locales.push((locale, ids));
    }
    locales.sort();
    Ok(locales)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn technics_and_spells_must_cost_mp_but_identify_and_fleeing() {
        use ActionCategory::{Attack, Magic, Technic};
        use TargetRule::{AllEnemies, SingleEnemy, User};

        let action = |category, target, effect, mp_cost| ActionDef {
            category,
            target,
            mp_cost,
            mp_per_target: false,
            effect,
            also: None,
            melee: false,
            hits: 1,
            secondary: None,
            shape: engine::Shape::default(),
        };
        let blow = || Effect::PhysicalDamage {
            power: 20,
            element: None,
        };
        assert!(pays_its_way(&action(Attack, SingleEnemy, blow(), 0)));
        assert!(pays_its_way(&action(
            Technic,
            SingleEnemy,
            Effect::Identify,
            0
        )));
        assert!(pays_its_way(&action(Technic, User, Effect::Flee, 0)));
        assert!(pays_its_way(&action(Technic, SingleEnemy, blow(), 2)));
        assert!(!pays_its_way(&action(Technic, SingleEnemy, blow(), 0)));
        assert!(!pays_its_way(&action(
            Magic,
            AllEnemies,
            Effect::Identify,
            0
        )));
    }

    #[test]
    fn counts_the_statuses_an_action_cures_with_its_second_effect() {
        let cure = |statuses: Vec<engine::StatusKind>| Effect::RemoveStatus { statuses };
        let mut def = ActionDef {
            category: ActionCategory::Item,
            target: TargetRule::SingleAlly,
            mp_cost: 0,
            mp_per_target: false,
            effect: cure(vec![engine::StatusKind::Poison]),
            also: None,
            melee: false,
            hits: 1,
            secondary: None,
            shape: engine::Shape::default(),
        };
        assert_eq!(statuses_cured(&def), 1);
        def.also = Some(Box::new(cure(vec![engine::StatusKind::Blind])));
        assert_eq!(statuses_cured(&def), 2);
    }

    #[test]
    fn accepts_kebab_case_ids_only() {
        let mut problems = Vec::new();

        for id in ["potion", "revive-feather", "fire-2"] {
            check_id("item", id, &mut problems);
        }
        assert_eq!(problems, Vec::<String>::new());

        for id in ["Potion", "revive_feather", "-fire", "a--b", ""] {
            check_id("item", id, &mut problems);
        }
        assert_eq!(problems.len(), 5);
    }
}
