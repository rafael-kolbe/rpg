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

use engine::{
    ActionDef, ActionId, Ai, AiAct, CombatantSetup, ItemDef, ItemId, MenuOrder, Passive, Stats,
};

use crate::mastery::PassiveEffect;

/// What every class knows from the start, outside the Mastery Tree.
const INNATE_ACTIONS: [&str; 1] = ["identify"];

pub use def::WorldDef;
pub use game::{BattleOrder, Game, GameCommand, GameError, HeroAfter, ShopGood};
pub use ids::{
    BoxId, ClassId, DialogueId, EquipmentId, Flag, HeroId, InstanceId, LootId, MonsterId, MusicId,
    NodeId, Position, QuestId, QuestItemId, RegionId, SetId, ShopId, SkillId, ToolId,
};
pub use save::{Board, GameMode, HeroState, Known, Posting, Progress, Save, SavedBattle};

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
    /// What every shop asks for `good`: its listed price. Loot is never
    /// sold to the party.
    #[must_use]
    pub fn listed_price(&self, good: &ShopGood) -> Option<u32> {
        match good {
            ShopGood::Item { id } => self.items.get(id).map(|item| item.price),
            ShopGood::Equipment { id } => self.map.equipment.get(id).map(|piece| piece.price),
            ShopGood::Tool { id } => self.map.tools.get(id).map(|tool| tool.price),
            ShopGood::Loot { .. } => None,
        }
    }

    /// What the shops ask for `good`, when some shop sells it.
    #[must_use]
    pub fn shop_price(&self, good: &ShopGood) -> Option<u32> {
        self.map
            .shops
            .values()
            .any(|shop| game::sells(shop, good))
            .then(|| self.listed_price(good))
            .flatten()
    }

    /// What any shop pays for one of `good`: a fifth of an item's or a
    /// piece's listed price, loot's own price. Tools are never sold.
    #[must_use]
    pub fn sale_price(&self, good: &ShopGood) -> Option<u32> {
        match good {
            ShopGood::Item { id } => self.items.get(id).map(|item| item.price / 5),
            ShopGood::Equipment { id } => self.map.equipment.get(id).map(|piece| piece.price / 5),
            ShopGood::Loot { id } => self.map.loot.get(id).map(|loot| loot.price),
            ShopGood::Tool { .. } => None,
        }
    }

    /// Battle stats of a hero in its current level and gear; `None` when
    /// the content does not know the hero or its class. Its passives add
    /// what they add for good: max HP and MP, a weapon mastery's
    /// Precision; the gear's Precision, Evasion and perfect dodge points.
    #[must_use]
    pub fn hero_stats(&self, hero: &HeroState) -> Option<Stats> {
        let class = self
            .map
            .classes
            .get(&self.map.heroes.get(&hero.hero)?.class)?;
        let mut gear = progression::equipment_of(self.worn(hero));
        let mut bonus = progression::StatBonus::default();
        for extra in self.gear_bonuses(hero) {
            for (total, more) in bonus.attributes.iter_mut().zip(extra.attributes()) {
                *total = total.saturating_add(more);
            }
            bonus.hp_percent += u32::from(extra.hp_percent);
            bonus.mp_percent += u32::from(extra.mp_percent);
            gear.critical_damage = gear
                .critical_damage
                .saturating_add(u16::from(extra.critical_damage) * 100);
            gear.precision = gear.precision.saturating_add(u16::from(extra.precision));
            gear.evasion = gear.evasion.saturating_add(u16::from(extra.evasion));
            gear.perfect_dodge = gear
                .perfect_dodge
                .saturating_add(u16::from(extra.perfect_dodge));
        }
        for (effect, numbers) in self.passives_of(hero) {
            let n = |name: &str| numbers.get(name).copied().unwrap_or(0);
            match effect {
                PassiveEffect::MaxHp => bonus.hp_percent += n("percent"),
                PassiveEffect::MaxMp => bonus.mp_percent += n("percent"),
                PassiveEffect::Critical => {
                    gear.critical_chance = gear
                        .critical_chance
                        .saturating_add(u8::try_from(n("percent")).unwrap_or(u8::MAX));
                }
                PassiveEffect::WeaponMastery { weapons } if weapons.contains(&gear.weapon) => {
                    gear.damage_percent = gear
                        .damage_percent
                        .saturating_add(u8::try_from(n("percent")).unwrap_or(u8::MAX));
                    gear.precision = gear
                        .precision
                        .saturating_add(u16::try_from(n("accuracy")).unwrap_or(u16::MAX));
                }
                PassiveEffect::StatusChance { weapons } if weapons.contains(&gear.weapon) => {
                    gear.precision = gear
                        .precision
                        .saturating_add(u16::try_from(n("accuracy")).unwrap_or(u16::MAX));
                }
                _ => {}
            }
        }
        Some(progression::hero_stats(class, hero.level, bonus, gear))
    }

    /// Keeps `hero`'s current HP and MP inside its max after a change of
    /// gear or skills lowered them.
    pub fn fit_pools(&self, hero: &mut HeroState) {
        if let Some(stats) = self.hero_stats(hero) {
            hero.hp = hero.hp.min(stats.max_hp);
            hero.mp = hero.mp.min(stats.max_mp);
        }
    }

    /// The hero's Mastery Tree: its class's.
    #[must_use]
    pub fn tree_of(&self, hero: &HeroState) -> Option<&mastery::TreeDef> {
        self.map.trees.get(&self.map.heroes.get(&hero.hero)?.class)
    }

    /// The hero's passive skills, each with the numbers of its level.
    fn passives_of<'a>(
        &'a self,
        hero: &'a HeroState,
    ) -> impl Iterator<Item = (&'a PassiveEffect, &'a BTreeMap<String, u32>)> + 'a {
        let tree = self.tree_of(hero);
        hero.mastery.skills.iter().filter_map(move |(id, picks)| {
            let skill = tree?.skills.get(id)?;
            let effect = skill.passive.as_ref()?;
            let level = skill.levels.get(picks.len().checked_sub(1)?)?;
            Some((effect, &level.first()?.numbers))
        })
    }

    /// What the hero's gear gives on top of its numbers: each worn piece's
    /// bonus, and the bonus of every set it wears whole.
    pub(crate) fn gear_bonuses<'a>(&'a self, hero: &'a HeroState) -> Vec<&'a def::GearBonus> {
        let worn: Vec<&EquipmentId> = hero.gear.values().collect();
        self.worn(hero)
            .map(|piece| &piece.bonus)
            .chain(
                self.map
                    .sets
                    .values()
                    .filter(|set| set.pieces.iter().all(|piece| worn.contains(&piece)))
                    .map(|set| &set.bonus),
            )
            .collect()
    }

    /// The pieces a hero wears.
    fn worn<'a>(&'a self, hero: &'a HeroState) -> impl Iterator<Item = &'a def::EquipmentDef> + 'a {
        hero.gear
            .values()
            .filter_map(|id| self.map.equipment.get(id))
    }

    /// The technics and spells the hero can use now: its active skills (at
    /// their level and choices) whose weapon, shield and element needs its
    /// gear meets, and what every class knows (Identify).
    #[must_use]
    pub fn hero_skills(&self, hero: &HeroState) -> BTreeMap<ActionId, ActionDef> {
        let mut skills = BTreeMap::new();
        let gear = progression::equipment_of(self.worn(hero));
        if let Some(tree) = self.tree_of(hero) {
            for (id, picks) in &hero.mastery.skills {
                let Some(skill) = tree.skills.get(id) else {
                    continue;
                };
                if skill.kind == mastery::SkillKind::Passive {
                    continue;
                }
                let action = ActionId::new(id.as_str());
                let Some(template) = self.actions.get(&action) else {
                    continue;
                };
                let shape = &template.shape;
                let fits = (shape.weapons.is_empty() || shape.weapons.contains(&gear.weapon))
                    && (!shape.needs_shield || gear.shield)
                    && (!shape.weapon_element || gear.element.is_some());
                if fits {
                    let mut def = mastery::skill_action(template, skill, picks);
                    if def.shape.mastery_power > 0 {
                        let power = u16::from(def.shape.mastery_power)
                            * u16::from(self.mastery_level_for(hero, gear.weapon));
                        if let engine::Effect::PhysicalDamage { power: p, .. } = &mut def.effect {
                            *p = p.saturating_add(power);
                        }
                    }
                    skills.insert(action, def);
                }
            }
        }
        for id in hero.guest_skills.iter().filter(|_| hero.guest) {
            if let Some(def) = self.actions.get(id) {
                skills.insert(id.clone(), def.clone());
            }
        }
        for innate in INNATE_ACTIONS {
            let action = ActionId::new(innate);
            if let Some(def) = self.actions.get(&action) {
                skills.insert(action, def.clone());
            }
        }
        skills
    }

    /// The level of the hero's mastery of `weapon` (0 without one).
    fn mastery_level_for(&self, hero: &HeroState, weapon: engine::WeaponKind) -> u8 {
        let Some(tree) = self.tree_of(hero) else {
            return 0;
        };
        hero.mastery
            .skills
            .iter()
            .filter_map(|(id, picks)| {
                let skill = tree.skills.get(id)?;
                match &skill.passive {
                    Some(PassiveEffect::WeaponMastery { weapons }) if weapons.contains(&weapon) => {
                        u8::try_from(picks.len()).ok()
                    }
                    _ => None,
                }
            })
            .max()
            .unwrap_or(0)
    }

    /// The hero's passives as the engine reads them in battle: its skills'
    /// and its gear's.
    fn battle_passives(&self, hero: &HeroState, gear: &engine::Equipment) -> Vec<Passive> {
        let mut passives = self.skill_passives(hero, gear);
        for bonus in self.gear_bonuses(hero) {
            passives.extend(bonus.passives.iter().cloned());
        }
        passives
    }

    /// What the hero's passive skills become in battle.
    fn skill_passives(&self, hero: &HeroState, gear: &engine::Equipment) -> Vec<Passive> {
        let percent = |numbers: &BTreeMap<String, u32>, name: &str| {
            u8::try_from(numbers.get(name).copied().unwrap_or(0)).unwrap_or(u8::MAX)
        };
        self.passives_of(hero)
            .filter_map(|(effect, numbers)| {
                let p = percent(numbers, "percent");
                Some(match effect {
                    PassiveEffect::SizeReading => Passive::SizeReading {
                        points: percent(numbers, "points"),
                    },
                    PassiveEffect::Counterattack => Passive::Counterattack { percent: p },
                    PassiveEffect::Toughness {
                        needs_shield,
                        magic,
                    } => {
                        if *needs_shield && !gear.shield {
                            return None;
                        }
                        Passive::Toughness {
                            defense: p,
                            magic_defense: if *magic { p } else { 0 },
                        }
                    }
                    PassiveEffect::ElementWard => Passive::ElementWard {
                        element: gear.element?,
                        percent: p,
                    },
                    PassiveEffect::StatusChance { weapons } if weapons.contains(&gear.weapon) => {
                        Passive::StatusChance { percent: p }
                    }
                    PassiveEffect::StatusResist => Passive::StatusResist { percent: p },
                    PassiveEffect::DamageVsAfflicted => Passive::DamageVsAfflicted { percent: p },
                    PassiveEffect::DamageVsElement { element } => Passive::DamageVsElement {
                        element: *element,
                        percent: p,
                    },
                    PassiveEffect::HealReceived => Passive::HealReceived { percent: p },
                    PassiveEffect::ProtectiveAura => Passive::ProtectiveAura { percent: p },
                    PassiveEffect::Martyrdom => Passive::Martyrdom { percent: p },
                    PassiveEffect::EchoChance => Passive::EchoChance { percent: p },
                    PassiveEffect::Triumph => Passive::Triumph { hp: p, mp: 0 },
                    PassiveEffect::Drain => Passive::Drain { hp: p, mp: 0 },
                    PassiveEffect::Channel => Passive::Channel { percent: p },
                    PassiveEffect::StatusBoost { status } => Passive::StatusBoost {
                        status: *status,
                        percent: p,
                    },
                    PassiveEffect::Guard { needs_shield } => {
                        if *needs_shield && !gear.shield {
                            return None;
                        }
                        Passive::Guard { percent: p }
                    }
                    // Folded into the stats or the element boosts instead.
                    PassiveEffect::WeaponMastery { .. }
                    | PassiveEffect::StatusChance { .. }
                    | PassiveEffect::MaxHp
                    | PassiveEffect::MaxMp
                    | PassiveEffect::Critical
                    | PassiveEffect::ElementBoost { .. } => return None,
                })
            })
            .collect()
    }

    /// Extra damage by element: the worn pieces', and the hero's passives
    /// (a school mastery, Devotion; with no element named, the weapon's).
    fn hero_element_boost(
        &self,
        hero: &HeroState,
        gear: &engine::Equipment,
    ) -> BTreeMap<engine::Element, u8> {
        let mut boost = progression::element_boost_of(self.worn(hero));
        for (effect, numbers) in self.passives_of(hero) {
            let PassiveEffect::ElementBoost { elements } = effect else {
                continue;
            };
            let percent =
                u8::try_from(numbers.get("percent").copied().unwrap_or(0)).unwrap_or(u8::MAX);
            let named: Vec<engine::Element> = if elements.is_empty() {
                gear.element.into_iter().collect()
            } else {
                elements.clone()
            };
            for element in named {
                let total = boost.entry(element).or_insert(0);
                *total = total.saturating_add(percent);
            }
        }
        boost
    }

    /// A hero as it enters a battle, carrying its HP, MP and what is left
    /// of a night's rest.
    #[must_use]
    pub fn hero_setup(&self, hero: &HeroState) -> Option<CombatantSetup> {
        let def = self.map.heroes.get(&hero.hero)?;
        let class = self.map.classes.get(&def.class)?;
        let stats = self.hero_stats(hero)?;
        let skills = self.hero_skills(hero);
        let actions: Vec<ActionId> = skills.keys().cloned().collect();
        // The hero's own gambits, or the class's (which cover every skill);
        // a hero follows those it can.
        let own = if def.gambits.is_empty() {
            &class.gambits
        } else {
            &def.gambits
        };
        let gambits = own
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
            element_boost: self.hero_element_boost(hero, &stats.equipment),
            lines: Vec::new(),
            escape_offer: None,
            status_immunities: Vec::new(),
            size: engine::Size::Medium,
            race: Some(engine::Race::Humanoid),
            sturdy: false,
            ranged: class.ranged,
            passives: self.battle_passives(hero, &stats.equipment),
            skills,
            ai: Some(Ai::Gambits(gambits)),
            hp: Some(hero.hp.clamp(1, stats.max_hp)),
            mp: Some(hero.mp.min(stats.max_mp)),
            well_rested: hero.well_rested,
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

    /// Where each monster is met (encounters on trails and at gathering
    /// spots, fixed fights), and whether it is the boss of a boss fight (its
    /// strongest foe).
    #[must_use]
    pub fn places_of_monsters(&self) -> BTreeMap<MonsterId, (Vec<InstanceId>, bool)> {
        let mut found: BTreeMap<MonsterId, (Vec<InstanceId>, bool)> = BTreeMap::new();
        let mut note = |monster: &MonsterId, instance: &InstanceId, boss: bool| {
            let entry = found.entry(monster.clone()).or_default();
            if !entry.0.contains(instance) {
                entry.0.push(instance.clone());
            }
            entry.1 |= boss;
        };
        let level = |m: &MonsterId| {
            self.map
                .monsters
                .get(m)
                .map_or(0, |def| def.battle.stats.level)
        };
        for (instance_id, instance) in &self.map.instances {
            let groups = instance
                .trails
                .iter()
                .flat_map(|trail| &trail.encounters)
                .chain(instance.nodes.values().flat_map(|node| match &node.kind {
                    def::NodeKind::Gather { encounters, .. } => encounters.as_slice(),
                    _ => &[],
                }));
            for group in groups {
                for monster in &group.monsters {
                    note(monster, instance_id, false);
                }
            }
            for node in instance.nodes.values() {
                if let def::NodeKind::Battle { monsters, boss, .. } = &node.kind {
                    // The boss of a boss fight is its strongest foe, not its escort.
                    let top = monsters.iter().map(level).max().unwrap_or(0);
                    for monster in monsters {
                        note(monster, instance_id, *boss && level(monster) == top);
                    }
                }
            }
        }
        found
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
                let called: &[String] = match &action.effect {
                    engine::Effect::Reanimate { into } => std::slice::from_ref(into),
                    engine::Effect::Summon { forms, .. } => forms,
                    _ => continue,
                };
                for into in called {
                    if !forms.contains_key(into)
                        && let Some(form) = self.monster_setup(&MonsterId::new(into))
                    {
                        pending.push(form.clone());
                        forms.insert(into.clone(), form);
                    }
                }
            }
        }
        forms
    }
}
