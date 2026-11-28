//! Campaign rules outside battle: the map and its fog of war, story flags,
//! dialogues, encounters, shops, experience and levels (`PLAN.md` §2 and §4).
//!
//! Like the engine, this crate does no I/O and keeps no clock: the server
//! loads the content into a [`World`], keeps a [`Game`] per player, feeds it
//! [`GameCommand`]s, runs the battles it asks for with the engine, and
//! stores its [`Progress`] and [`Save`].
//!
//! | Module | Contents |
//! | --- | --- |
//! | [`def`] | The world as content describes it |
//! | [`game`] | A game in progress: commands, scenes, battles and rewards |
//! | [`progression`] | Levels, experience, hero stats |
//! | [`save`] | What is stored between sessions |
//! | [`validate`] | Checks that content references exist |
//! | [`view`] | What the player sees (sent to the client) |

pub mod def;
pub mod game;
mod ids;
pub mod mastery;
pub mod progression;
pub mod save;
#[cfg(test)]
mod test_world;
pub mod validate;
pub mod view;

use std::collections::BTreeMap;

use engine::{ActionDef, ActionId, Ai, AiAct, CombatantSetup, ItemDef, ItemId, MenuOrder, Stats};

pub use def::WorldDef;
pub use game::{BattleOrder, Game, GameCommand, GameError, ShopGood};
pub use ids::{
    ClassId, DialogueId, EquipmentId, Flag, HeroId, InstanceId, MonsterId, NodeId, Position,
    QuestItemId, RegionId, ShopId, SkillId, ToolId,
};
pub use save::{GameMode, HeroState, Known, Progress, Save, SavedBattle};

/// Everything the rules read: the world, plus the action and item
/// definitions battles need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    /// Regions, instances, heroes, monsters, dialogues, shops, equipment.
    pub map: WorldDef,
    /// Every action, by id.
    pub actions: BTreeMap<ActionId, ActionDef>,
    /// Every item, by id.
    pub items: BTreeMap<ItemId, ItemDef>,
    /// Where actions and items sit in the battle menus.
    pub menu: MenuOrder,
}

impl World {
    /// Battle stats of a hero in its current level and gear; `None` when
    /// the content does not know the hero or its class.
    #[must_use]
    pub fn hero_stats(&self, hero: &HeroState) -> Option<Stats> {
        let class = self
            .map
            .classes
            .get(&self.map.heroes.get(&hero.hero)?.class)?;
        let gear = progression::equipment_of(self.worn(hero));
        Some(progression::hero_stats(class, hero.level, gear))
    }

    /// The pieces a hero wears.
    fn worn<'a>(&'a self, hero: &'a HeroState) -> impl Iterator<Item = &'a def::EquipmentDef> + 'a {
        [&hero.weapon, &hero.armor, &hero.accessory]
            .into_iter()
            .flatten()
            .filter_map(|id| self.map.equipment.get(id))
    }

    /// A hero as it enters a battle, carrying its HP and MP.
    #[must_use]
    pub fn hero_setup(&self, hero: &HeroState) -> Option<CombatantSetup> {
        let def = self.map.heroes.get(&hero.hero)?;
        let class = self.map.classes.get(&def.class)?;
        let stats = self.hero_stats(hero)?;
        let actions = progression::known_actions(class, hero.level);
        // The class gambits cover every level; a hero follows those it can.
        let gambits = class
            .gambits
            .iter()
            .filter(|gambit| match &gambit.act {
                AiAct::Action { id } => actions.contains(id),
                AiAct::Attack | AiAct::Item { .. } => true,
            })
            .cloned()
            .collect();
        Some(CombatantSetup {
            name: format!("hero-{}", hero.hero),
            attack: class.attack.clone(),
            actions,
            element: engine::Attunement::default(),
            items: if hero.guest {
                def.guest_items.clone()
            } else {
                BTreeMap::new()
            },
            immune_to: Vec::new(),
            element_boost: progression::element_boost_of(self.worn(hero)),
            lines: Vec::new(),
            escape_offer: None,
            status_immunities: Vec::new(),
            // Heroes earn passives in the Mastery tree, which is not built yet.
            passives: Vec::new(),
            ai: Some(Ai::Gambits(gambits)),
            hp: Some(hero.hp.clamp(1, stats.max_hp)),
            mp: Some(hero.mp.min(stats.max_mp)),
            stats,
            guest: hero.guest,
            leader: false,
        })
    }

    /// A monster as it enters a battle.
    #[must_use]
    pub fn monster_setup(&self, monster: &MonsterId) -> Option<CombatantSetup> {
        Some(self.map.monsters.get(monster)?.battle.clone())
    }

    /// The creatures `enemies` can raise a fallen ally into or call into the
    /// battle ([`engine::Effect::Reanimate`] and [`engine::Effect::Summon`]
    /// name a monster id), and those these creatures can bring in turn.
    #[must_use]
    pub fn forms_for(&self, enemies: &[CombatantSetup]) -> BTreeMap<String, CombatantSetup> {
        let mut forms = BTreeMap::new();
        let mut pending: Vec<CombatantSetup> = enemies.to_vec();
        while let Some(setup) = pending.pop() {
            for action in setup.actions.iter().filter_map(|id| self.actions.get(id)) {
                let into = match &action.effect {
                    engine::Effect::Reanimate { into } => into,
                    engine::Effect::Summon { form, .. } => form,
                    _ => continue,
                };
                if !forms.contains_key(into)
                    && let Some(form) = self.monster_setup(&MonsterId::new(into))
                {
                    pending.push(form.clone());
                    forms.insert(into.clone(), form);
                }
            }
        }
        forms
    }
}
