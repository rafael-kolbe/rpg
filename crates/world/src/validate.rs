//! Checks of `content/world/` that JSON parsing cannot do: every reference
//! points at something that exists, monsters and heroes can actually enter a
//! battle, and a battle effect is always the last of its list. Run by
//! `content-check` (and so by `make check`).

use std::collections::{BTreeMap, BTreeSet};

use engine::{Battle, BattleSetup, Encounter, ItemId, Opening, PartyControl};

use crate::World;
use crate::def::{Condition, NodeKind, QuestGoal, Slot, StoryEffect};
use crate::ids::{
    DialogueId, EquipmentId, HeroId, MonsterId, MusicId, Position, QuestId, QuestItemId, SetId,
    ToolId,
};
use crate::progression::MAX_LEVEL;
use crate::save::HeroState;

/// Most enemies in one fight (the battle screen's room).
const MAX_ENEMIES: usize = 4;

/// Every problem found, as readable sentences; empty when the world is sound.
#[must_use]
pub fn problems(world: &World) -> Vec<String> {
    let mut check = Checker {
        world,
        problems: Vec::new(),
    };
    check.start();
    check.heroes();
    check.monsters();
    check.instances();
    check.dialogues();
    check.shops();
    check.equipment();
    check.sets();
    check.quests();
    check.rewards();
    check.trees();
    check.problems
}

/// Fluent message ids the world needs in every locale.
#[must_use]
pub fn message_ids(world: &World) -> Vec<String> {
    let map = &world.map;
    let mut ids = Vec::new();
    ids.extend(map.regions.iter().map(|id| format!("region-{id}")));
    ids.extend(map.instances.keys().map(|id| format!("instance-{id}")));
    ids.extend(map.classes.keys().map(|id| format!("class-{id}")));
    for tree in map.trees.values() {
        ids.extend(tree.paths.iter().map(|path| format!("ui-wiki-path-{path}")));
        for (id, skill) in &tree.skills {
            ids.push(format!("skill-{id}"));
            ids.push(format!("skill-{id}.description"));
            let has_effect = skill
                .levels
                .iter()
                .flatten()
                .any(|o| o.pick == crate::mastery::Trait::Effect);
            if has_effect {
                ids.push(format!("skill-{id}.effect"));
            }
        }
    }
    ids.extend(map.heroes.keys().map(|id| format!("hero-{id}")));
    ids.extend(map.monsters.keys().map(|id| format!("monster-{id}")));
    for monster in map.monsters.values() {
        monster_message_ids(monster, &mut ids);
    }
    ids.extend(map.equipment.keys().map(|id| format!("equipment-{id}")));
    ids.extend(map.sets.keys().map(|id| format!("set-{id}")));
    for (instance_id, instance) in &map.instances {
        ids.extend(
            instance
                .trails
                .iter()
                .filter_map(|t| t.closed_notice.clone()),
        );
        for (node_id, node) in &instance.nodes {
            ids.push(format!("place-{instance_id}-{node_id}"));
            for set in &node.thoughts {
                ids.extend(
                    (1..=set.count)
                        .map(|n| format!("thought-{instance_id}-{node_id}-{}-{n}", set.key)),
                );
            }
        }
    }
    // What a closed way answers with nothing more specific to say.
    ids.push("notice-way-closed".to_owned());
    for id in map.tools.keys() {
        ids.push(format!("tool-{id}"));
        ids.push(format!("tool-{id}.description"));
        ids.push(format!("tool-{id}.needed"));
    }
    for id in &map.quest_items {
        ids.push(format!("quest-item-{id}"));
        ids.push(format!("quest-item-{id}.description"));
    }
    ids.extend(map.loot.keys().map(|id| format!("loot-{id}")));
    ids.extend(map.quests.keys().map(|id| format!("quest-{id}")));
    for id in map.boxes.keys() {
        ids.push(format!("box-{id}"));
        ids.push(format!("box-{id}.description"));
    }
    for dialogue in map.dialogues.values() {
        objective_ids(&dialogue.effects, &mut ids);
        for choice in &dialogue.choices {
            objective_ids(&choice.effects, &mut ids);
        }
    }
    for instance in map.instances.values() {
        for node in instance.nodes.values() {
            if let NodeKind::Battle { on_win, .. } = &node.kind {
                objective_ids(on_win, &mut ids);
            }
        }
    }
    for (id, dialogue) in &map.dialogues {
        for (n, speaker) in dialogue.lines.iter().enumerate() {
            ids.push(format!("dialogue-{id}-{}", n + 1));
            ids.extend(speaker.clone());
        }
        ids.extend((1..=dialogue.choices.len()).map(|n| format!("dialogue-{id}-choice-{n}")));
    }
    for instance in map.instances.values() {
        for node in instance.nodes.values() {
            ids.extend(node.label.clone());
            if let NodeKind::Npc { name, .. } = &node.kind {
                ids.push(name.clone());
            }
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

/// The objective messages effects show, including after their battles.
/// What a monster says in battle (its lines, an escape offer) and its note
/// in the wiki.
fn monster_message_ids(monster: &crate::def::MonsterDef, ids: &mut Vec<String>) {
    ids.extend(
        monster
            .wiki_tag
            .iter()
            .map(|tag| format!("ui-wiki-tag-{tag}")),
    );
    ids.extend(monster.battle.lines.iter().map(|line| line.message.clone()));
    ids.extend(
        monster
            .battle
            .escape_offer
            .iter()
            .map(|offer| offer.message.clone()),
    );
}

/// The music the world plays: the places' and the battles' own. Each needs
/// its file in the client (`web/public/music/<id>.ogg` and `<id>.json`).
#[must_use]
pub fn music_ids(world: &World) -> BTreeSet<MusicId> {
    let map = &world.map;
    let mut ids = BTreeSet::new();
    for dialogue in map.dialogues.values() {
        battle_music(&dialogue.effects, &mut ids);
        for choice in &dialogue.choices {
            battle_music(&choice.effects, &mut ids);
        }
    }
    for instance in map.instances.values() {
        ids.extend(instance.music.clone());
        for node in instance.nodes.values() {
            if let NodeKind::Battle { music, on_win, .. } = &node.kind {
                ids.extend(music.clone());
                battle_music(on_win, &mut ids);
            }
        }
    }
    ids
}

fn battle_music(effects: &[StoryEffect], ids: &mut BTreeSet<MusicId>) {
    for effect in effects {
        if let StoryEffect::Battle {
            music,
            on_win,
            on_escape,
            ..
        } = effect
        {
            ids.extend(music.clone());
            battle_music(on_win, ids);
            battle_music(on_escape, ids);
        }
    }
}

fn objective_ids(effects: &[StoryEffect], ids: &mut Vec<String>) {
    for effect in effects {
        match effect {
            StoryEffect::Objective {
                message: Some(message),
            } => ids.push(message.clone()),
            StoryEffect::Battle {
                on_win, on_escape, ..
            } => {
                objective_ids(on_win, ids);
                objective_ids(on_escape, ids);
            }
            _ => {}
        }
    }
}

struct Checker<'a> {
    world: &'a World,
    problems: Vec<String>,
}

impl Checker<'_> {
    fn report(&mut self, problem: String) {
        self.problems.push(problem);
    }

    fn position(&mut self, owner: &str, position: &Position) {
        let exists = self
            .world
            .map
            .instances
            .get(&position.instance)
            .is_some_and(|instance| instance.nodes.contains_key(&position.node));
        if !exists {
            self.report(format!(
                "{owner}: no node `{}` in instance `{}`",
                position.node, position.instance
            ));
        }
    }

    /// A drop's count is `[min, max]` with 1 ≤ min ≤ max; a Unique piece
    /// drops alone, at 0.01%.
    fn drop_rules(
        &mut self,
        owner: &str,
        what: &str,
        rarity: Option<engine::Rarity>,
        chance: crate::def::Chance,
        count: crate::def::DropCount,
    ) {
        let crate::def::DropCount(min, max) = count;
        if min == 0 || max < min {
            self.report(format!(
                "{owner}: the drop of `{what}` must count 1 or more, min ≤ max"
            ));
        }
        if rarity == Some(engine::Rarity::Unique)
            && (chance != crate::def::Chance::UNIQUE || max != 1)
        {
            self.report(format!(
                "{owner}: `{what}` is Unique: it drops alone, at 0.01%"
            ));
        }
    }

    fn item(&mut self, owner: &str, item: &ItemId) {
        if !self.world.items.contains_key(item) {
            self.report(format!("{owner}: unknown item `{item}`"));
        }
    }

    fn hero(&mut self, owner: &str, hero: &HeroId) {
        if !self.world.map.heroes.contains_key(hero) {
            self.report(format!("{owner}: unknown hero `{hero}`"));
        }
    }

    fn quest_item(&mut self, owner: &str, id: &QuestItemId) {
        if !self.world.map.quest_items.contains(id) {
            self.report(format!("{owner}: unknown quest item `{id}`"));
        }
    }

    fn tool(&mut self, owner: &str, id: &ToolId) {
        if !self.world.map.tools.contains_key(id) {
            self.report(format!("{owner}: unknown tool `{id}`"));
        }
    }

    /// The tools a `when` asks for exist.
    fn condition(&mut self, owner: &str, condition: &Condition) {
        for tool in &condition.tools {
            self.tool(owner, tool);
        }
        for hero in &condition.party {
            self.hero(owner, hero);
        }
    }

    fn piece(&mut self, owner: &str, id: &EquipmentId) {
        if !self.world.map.equipment.contains_key(id) {
            self.report(format!("{owner}: unknown equipment `{id}`"));
        }
    }

    fn dialogue(&mut self, owner: &str, id: &DialogueId) {
        if !self.world.map.dialogues.contains_key(id) {
            self.report(format!("{owner}: unknown dialogue `{id}`"));
        }
    }

    fn quest(&mut self, owner: &str, quest: &QuestId) {
        if !self.world.map.quests.contains_key(quest) {
            self.report(format!("{owner}: unknown quest `{quest}`"));
        }
    }

    /// What a node's kind refers to exists and makes sense.
    fn node_kind(&mut self, owner: &str, kind: &NodeKind) {
        match kind {
            NodeKind::Path | NodeKind::Temple | NodeKind::Inn { .. } | NodeKind::Sealed => {}
            NodeKind::Trainer { classes } => {
                for class in classes {
                    if !self.world.map.trees.contains_key(class) {
                        self.report(format!(
                            "{owner}: trainer of `{class}`, a class without a tree"
                        ));
                    }
                }
            }
            NodeKind::Gather {
                quest,
                min,
                max,
                encounters,
            } => {
                self.quest(owner, quest);
                let gathers = self
                    .world
                    .map
                    .quests
                    .get(quest)
                    .is_some_and(|def| matches!(def.goal, QuestGoal::Gather { .. }));
                if !gathers {
                    self.report(format!("{owner}: `{quest}` is not a gathering mission"));
                }
                if min > max || *max == 0 {
                    self.report(format!("{owner}: gathers {min}..={max}"));
                }
                if encounters.is_empty() {
                    self.report(format!("{owner}: gathering needs fights to draw"));
                }
                for group in encounters {
                    self.fight(owner, &group.monsters);
                }
            }
            NodeKind::Exit { to } => self.position(owner, to),
            NodeKind::Battle {
                monsters,
                on_win,
                when,
                ..
            } => {
                self.fight(owner, monsters);
                self.effects(owner, on_win);
                self.condition(owner, when);
            }
            NodeKind::Chest {
                items, equipment, ..
            } => {
                for item in items.keys() {
                    self.item(owner, item);
                }
                for piece in equipment {
                    self.piece(owner, piece);
                }
            }
            NodeKind::Npc { talks, .. } => {
                for talk in talks {
                    self.dialogue(owner, &talk.dialogue);
                }
            }
            NodeKind::Shop { shop } => {
                if !self.world.map.shops.contains_key(shop) {
                    self.report(format!("{owner}: unknown shop `{shop}`"));
                }
            }
        }
    }

    /// Every tree belongs to a known class and keeps the tree rules.
    fn trees(&mut self) {
        for (class, tree) in &self.world.map.trees {
            if !self.world.map.classes.contains_key(class) {
                self.problems
                    .push(format!("trees.json: unknown class `{class}`"));
            }
            self.problems.extend(crate::mastery::problems(class, tree));
        }
    }

    fn quests(&mut self) {
        for (id, quest) in &self.world.map.quests {
            let owner = format!("quest `{id}`");
            let count = &quest.goal.count();
            if *count == 0 {
                self.report(format!("{owner}: goal of 0"));
            }
            if let QuestGoal::Kill { monsters, .. } = &quest.goal {
                for monster in monsters {
                    if !self.world.map.monsters.contains_key(monster) {
                        self.report(format!("{owner}: unknown monster `{monster}`"));
                    }
                }
            }
            if let QuestGoal::Collect { item, .. } = &quest.goal {
                self.quest_item(&owner, item);
                let dropped = self
                    .world
                    .map
                    .monsters
                    .values()
                    .any(|m| m.quest_drop.as_ref() == Some(item));
                if !dropped {
                    self.report(format!("{owner}: no monster drops `{item}`"));
                }
            } else if quest.board {
                self.report(format!("{owner}: a board mission collects proofs"));
            }
            if !self.world.map.rewards.contains_key(&quest.rank) {
                self.report(format!("{owner}: no reward for its rank"));
            }
            for id in &quest.boxes {
                if !self.world.map.boxes.contains_key(id) {
                    self.report(format!("{owner}: unknown box `{id}`"));
                }
            }
            for event in &quest.events {
                self.dialogue(&owner, &event.dialogue);
                if event.at == 0 || event.at > *count {
                    self.report(format!(
                        "{owner}: event at {} outside 1..={count}",
                        event.at
                    ));
                }
            }
        }
    }

    /// What the ranks and the boxes pay exists; a box holds something.
    fn rewards(&mut self) {
        for (rank, reward) in &self.world.map.rewards {
            let owner = format!("rewards.json `{rank:?}`");
            if reward.kalds.0 > reward.kalds.1 {
                self.report(format!("{owner}: its kalds go from more to less"));
            }
            for piece in &reward.equipment {
                self.piece(&owner, piece);
            }
        }
        for (id, def) in &self.world.map.boxes {
            let owner = format!("box `{id}`");
            if def.pieces.is_empty() {
                self.report(format!("{owner}: holds nothing"));
            }
            for piece in &def.pieces {
                self.piece(&owner, piece);
            }
        }
    }

    /// A trail's groups hold common foes only: an Elite or a rare one comes
    /// by its own draw.
    fn commons_only(&mut self, owner: &str, monsters: &[MonsterId]) {
        for monster in monsters {
            let rank = self.rank_of(monster);
            if rank.is_some_and(|rank| !rank.is_common()) {
                self.report(format!(
                    "{owner}: `{monster}` is not common, yet a trail's group draws it"
                ));
            }
        }
    }

    fn rank_of(&self, monster: &MonsterId) -> Option<engine::MonsterRank> {
        self.world
            .map
            .monsters
            .get(monster)
            .map(|def| def.battle.rank)
    }

    /// The place's Elite is an Elite; a rare foe is a Miniboss in 2 or 3
    /// spots or a Boss in one, never where the party rests, coming back
    /// after a span of hours.
    fn elite_and_rares(&mut self, owner: &str, instance: &crate::def::InstanceDef) {
        if let Some(elite) = &instance.elite {
            if self.rank_of(&elite.monster) != Some(engine::MonsterRank::Elite) {
                self.report(format!(
                    "{owner}: its elite `{}` is not an Elite",
                    elite.monster
                ));
            }
            self.condition(owner, &elite.when);
        }
        for rare in &instance.rares {
            let spots = match self.rank_of(&rare.monster) {
                Some(engine::MonsterRank::Miniboss) => 2..=3,
                Some(engine::MonsterRank::Boss) => 1..=1,
                _ => {
                    self.report(format!(
                        "{owner}: rare `{}` is neither a Miniboss nor a Boss",
                        rare.monster
                    ));
                    continue;
                }
            };
            if !spots.contains(&rare.nodes.len()) {
                self.report(format!(
                    "{owner}: rare `{}` needs {spots:?} spots",
                    rare.monster
                ));
            }
            let [low, high] = rare.respawn_hours;
            if low == 0 || low > high {
                self.report(format!(
                    "{owner}: rare `{}` comes back after a bad span of hours",
                    rare.monster
                ));
            }
            for node in &rare.nodes {
                match instance.nodes.get(node).map(|def| &def.kind) {
                    None => self.report(format!("{owner}: rare at unknown node `{node}`")),
                    Some(NodeKind::Temple | NodeKind::Inn { .. }) => self.report(format!(
                        "{owner}: rare `{}` at `{node}`, a place to rest",
                        rare.monster
                    )),
                    Some(_) => {}
                }
            }
        }
    }

    fn fight(&mut self, owner: &str, monsters: &[MonsterId]) {
        if monsters.is_empty() || monsters.len() > MAX_ENEMIES {
            self.report(format!("{owner}: a fight needs 1..={MAX_ENEMIES} monsters"));
        }
        for monster in monsters {
            if !self.world.map.monsters.contains_key(monster) {
                self.report(format!("{owner}: unknown monster `{monster}`"));
            }
        }
    }

    fn effects(&mut self, owner: &str, effects: &[StoryEffect]) {
        for (index, effect) in effects.iter().enumerate() {
            match effect {
                StoryEffect::SetFlag { .. }
                | StoryEffect::Kalds { .. }
                | StoryEffect::Heal
                | StoryEffect::Objective { .. }
                | StoryEffect::SetRank { .. }
                | StoryEffect::Sky { .. }
                | StoryEffect::Autosave => {}
                StoryEffect::TakeQuestItem { item } => self.quest_item(owner, item),
                StoryEffect::Join { hero, level, .. } => {
                    self.hero(owner, hero);
                    if level.is_some_and(|level| level == 0 || level > MAX_LEVEL) {
                        self.report(format!("{owner}: join level out of 1..=99"));
                    }
                }
                StoryEffect::Leave { hero } => self.hero(owner, hero),
                StoryEffect::StartQuest { quest, .. } => {
                    self.quest(owner, quest);
                    if self
                        .world
                        .map
                        .quests
                        .get(quest)
                        .is_some_and(|def| def.board)
                    {
                        self.report(format!(
                            "{owner}: `{quest}` is the board's, taken there, not started"
                        ));
                    }
                }
                StoryEffect::Travel { to } => self.position(owner, to),
                StoryEffect::Scene { dialogue } => self.dialogue(owner, dialogue),
                StoryEffect::Give { item, .. } => self.item(owner, item),
                StoryEffect::GiveEquipment { id } => self.piece(owner, id),
                StoryEffect::Battle {
                    monsters,
                    on_win,
                    on_escape,
                    ..
                } => {
                    if index + 1 != effects.len() {
                        self.report(format!("{owner}: a battle effect must be the last"));
                    }
                    self.fight(owner, monsters);
                    self.effects(owner, on_win);
                    self.effects(owner, on_escape);
                }
            }
        }
    }

    /// Starts a battle to let the engine validate the fighters.
    fn can_fight(
        &mut self,
        owner: &str,
        party: Vec<engine::CombatantSetup>,
        enemy: engine::CombatantSetup,
    ) {
        let setup = BattleSetup {
            encounter: Encounter {
                opening: Opening::Normal,
                inventory: BTreeMap::new(),
                forms: self.world.forms_for(std::slice::from_ref(&enemy)),
                party,
                enemies: vec![enemy],
            },
            actions: self.world.actions.clone(),
            items: self.world.items.clone(),
        };
        if let Err(error) = Battle::new(setup, 0, PartyControl::Ai) {
            self.report(format!("{owner}: {error}"));
        }
    }

    fn start(&mut self) {
        let start = &self.world.map.start;
        self.position("start", &start.position.clone());
        if start.party.is_empty() {
            self.report("start: the party is empty".to_owned());
        }
        for hero in &start.party.clone() {
            self.hero("start", hero);
        }
        for item in start.inventory.keys() {
            self.item("start", item);
        }
    }

    fn heroes(&mut self) {
        let Some(monster) = self.world.map.monsters.keys().next().cloned() else {
            self.report("no monsters".to_owned());
            return;
        };
        let Some(enemy) = self.world.monster_setup(&monster) else {
            return;
        };
        for (id, def) in &self.world.map.heroes {
            let owner = format!("hero `{id}`");
            if !self.world.map.classes.contains_key(&def.class) {
                self.report(format!("{owner}: unknown class `{}`", def.class));
                continue;
            }
            let gear = &self.world.map.classes[&def.class].gear;
            for (slot, piece) in &def.gear {
                self.piece(&owner, piece);
                if let Some(worn) = self.world.map.equipment.get(piece)
                    && (worn.slot != *slot || !gear.fits(worn))
                {
                    self.report(format!("{owner}: cannot wear `{piece}` there"));
                }
            }
            self.mastery_start(&owner, id, def);
            for gambit in &def.gambits {
                let known = match &gambit.act {
                    engine::AiAct::Action { id } => self.world.actions.contains_key(id),
                    engine::AiAct::Item { id } => self.world.items.contains_key(id),
                    engine::AiAct::Attack => true,
                };
                if !known {
                    self.report(format!("{owner}: a gambit uses an unknown action or item"));
                }
            }
            for level in [1, MAX_LEVEL] {
                let state = HeroState::new(self.world, id, level);
                if let Some(setup) = self.world.hero_setup(&state) {
                    self.can_fight(
                        &format!("{owner} at level {level}"),
                        vec![setup],
                        enemy.clone(),
                    );
                }
            }
        }
    }

    /// A hero's starting skills exist in its class's tree, and its starting
    /// Mastery level pays for them in that order.
    fn mastery_start(&mut self, owner: &str, id: &HeroId, def: &crate::def::HeroDef) {
        let tree = self.world.map.trees.get(&def.class);
        if tree.is_none() && !def.mastery.skills.is_empty() {
            self.report(format!("{owner}: has skills but its class has no tree"));
            return;
        }
        let Some(tree) = tree else {
            return;
        };
        let mut mastery = crate::mastery::HeroMastery {
            level: def.mastery.level,
            ..crate::mastery::HeroMastery::default()
        };
        for raise in &def.mastery.skills {
            if let Err(error) = mastery.raise(tree, &raise.skill, raise.pick) {
                self.report(format!(
                    "{owner}: cannot start with `{}`: {error}",
                    raise.skill
                ));
            }
        }
        let _ = id;
    }

    fn monsters(&mut self) {
        let Some(hero) = self.world.map.start.party.first().cloned() else {
            return;
        };
        let state = HeroState::new(self.world, &hero, 1);
        let Some(party) = self.world.hero_setup(&state) else {
            return;
        };
        for (id, def) in &self.world.map.monsters {
            let owner = format!("monster `{id}`");
            if def.battle.name != format!("monster-{id}") {
                self.report(format!("{owner}: its name must be `monster-{id}`"));
            }
            if def.battle.race.is_none() {
                self.report(format!("{owner}: a monster needs a race"));
            }
            if def.kalds.0 > def.kalds.1 {
                self.report(format!("{owner}: its kalds go from more to less"));
            }
            self.passive_actions(&owner, &def.battle.passives);
            for drop in &def.drops {
                self.item(&owner, &drop.item);
                let rarity = self.world.items.get(&drop.item).map(|i| i.rarity);
                self.drop_rules(&owner, drop.item.as_str(), rarity, drop.chance, drop.count);
            }
            for drop in &def.equipment_drops {
                self.piece(&owner, &drop.id);
                let rarity = self.world.map.equipment.get(&drop.id).map(|e| e.rarity);
                self.drop_rules(&owner, drop.id.as_str(), rarity, drop.chance, drop.count);
            }
            for item in &def.quest_items {
                self.quest_item(&owner, item);
            }
            for drop in &def.loot {
                let rarity = self.world.map.loot.get(&drop.id).map(|l| l.rarity);
                if rarity.is_none() {
                    self.report(format!("{owner}: unknown loot `{}`", drop.id));
                }
                self.drop_rules(&owner, drop.id.as_str(), rarity, drop.chance, drop.count);
            }
            if let Some(proof) = &def.quest_drop {
                self.quest_item(&owner, proof);
                let asked =
                    self.world.map.quests.values().any(
                        |q| matches!(&q.goal, QuestGoal::Collect { item, .. } if item == proof),
                    );
                if !asked {
                    self.report(format!(
                        "{owner}: no mission collects `{proof}`, so it never drops"
                    ));
                }
            }
            // The AI skips what it cannot pay for: such an action never shows.
            for action in &def.battle.actions {
                if let Some(cost) = self.world.actions.get(action).map(|a| a.mp_cost)
                    && cost > def.battle.stats.max_mp
                {
                    self.report(format!(
                        "{owner}: `{action}` costs {cost} MP, but it has {}",
                        def.battle.stats.max_mp
                    ));
                }
            }
            self.can_fight(&owner, vec![party.clone()], def.battle.clone());
        }
    }

    fn instances(&mut self) {
        let mut cells = BTreeMap::new();
        for (id, instance) in &self.world.map.instances {
            let owner = format!("instance `{id}`");
            if !self.world.map.regions.contains(&instance.region) {
                self.report(format!("{owner}: unknown region `{}`", instance.region));
            }
            if let Some(cell) = instance.cell
                && let Some(other) = cells.insert(cell, id)
            {
                self.report(format!(
                    "{owner}: world map square {cell:?} already holds `{other}`"
                ));
            }
            for trail in &instance.trails {
                for end in [&trail.a, &trail.b] {
                    if !instance.nodes.contains_key(end) {
                        self.report(format!("{owner}: a trail ends at unknown node `{end}`"));
                    }
                }
                if trail.chance > 100 {
                    self.report(format!("{owner}: trail chance above 100%"));
                }
                self.condition(&owner, &trail.when);
                if let Some(scene) = &trail.closed_scene {
                    self.dialogue(&owner, scene);
                }
                for group in &trail.encounters {
                    self.fight(&owner, &group.monsters);
                    self.condition(&owner, &group.when);
                    self.commons_only(&owner, &group.monsters);
                }
                // A place to rest is safe: no fight on the way in, and none
                // to ambush there.
                let rests = [&trail.a, &trail.b].into_iter().find(|end| {
                    instance.nodes.get(*end).is_some_and(|node| {
                        matches!(node.kind, NodeKind::Temple | NodeKind::Inn { .. })
                    })
                });
                if let Some(rest) = rests
                    && (trail.chance > 0 || !trail.encounters.is_empty())
                {
                    self.report(format!(
                        "{owner}: the trail `{}`–`{}` has monsters, but `{rest}` is a place to rest",
                        trail.a, trail.b
                    ));
                }
            }
            self.elite_and_rares(&owner, instance);
            if let Some(hub) = &instance.hub
                && !instance.nodes.contains_key(hub)
            {
                self.report(format!("{owner}: unknown hub node `{hub}`"));
            }
            for (node_id, node) in &instance.nodes {
                let owner = format!("{owner}, node `{node_id}`");
                if node.x > 1000 || node.y > 1000 {
                    self.report(format!("{owner}: outside the 1000×1000 box"));
                }
                self.condition(&owner, &node.when);
                for event in &node.events {
                    self.dialogue(&owner, &event.dialogue);
                    self.condition(&owner, &event.when);
                }
                for set in &node.thoughts {
                    self.condition(&owner, &set.when);
                    if set.count == 0 {
                        self.report(format!("{owner}: thoughts `{}` have no lines", set.key));
                    }
                }
                for talk in &node.banter {
                    self.condition(&owner, &talk.when);
                    self.dialogue(&owner, &talk.dialogue);
                }
                self.node_kind(&owner, &node.kind);
            }
        }
    }

    fn dialogues(&mut self) {
        for (id, dialogue) in &self.world.map.dialogues {
            let owner = format!("dialogue `{id}`");
            if dialogue.lines.is_empty() {
                self.report(format!("{owner}: no lines"));
            }
            for choice in &dialogue.choices {
                self.effects(&owner, &choice.effects);
            }
            self.effects(&owner, &dialogue.effects);
            let choice_battles = dialogue.choices.iter().any(|choice| {
                choice
                    .effects
                    .iter()
                    .any(|effect| matches!(effect, StoryEffect::Battle { .. }))
            });
            if choice_battles && !dialogue.effects.is_empty() {
                self.report(format!(
                    "{owner}: a choice that starts a battle leaves no room for the scene's effects"
                ));
            }
        }
    }

    fn shops(&mut self) {
        for (id, shop) in &self.world.map.shops {
            let owner = format!("shop `{id}`");
            for id in &shop.items {
                self.item(&owner, id);
            }
            for id in &shop.equipment {
                self.piece(&owner, id);
            }
            for id in &shop.tools {
                self.tool(&owner, id);
            }
        }
    }

    /// Each set has two pieces or more, all known, none in another set; what
    /// it sets off and carves from foes exists.
    fn sets(&mut self) {
        let mut seen: BTreeMap<&EquipmentId, &SetId> = BTreeMap::new();
        for (id, set) in &self.world.map.sets {
            let owner = format!("set `{id}`");
            if set.pieces.len() < 2 {
                self.report(format!("{owner}: a set needs two pieces or more"));
            }
            for piece in &set.pieces {
                if !self.world.map.equipment.contains_key(piece) {
                    self.report(format!("{owner}: unknown piece `{piece}`"));
                }
                if let Some(other) = seen.insert(piece, id) {
                    self.report(format!("{owner}: `{piece}` is already in set `{other}`"));
                }
            }
            self.passive_actions(&owner, &set.bonus.passives);
            self.bounties(&owner, &set.bonus.bounties);
        }
    }

    /// The items a piece carves from foes exist.
    fn bounties(&mut self, owner: &str, bounties: &[crate::def::Bounty]) {
        for bounty in bounties {
            self.item(owner, &bounty.item);
        }
    }

    /// The actions passives set off exist.
    fn passive_actions(&mut self, owner: &str, passives: &[engine::Passive]) {
        for passive in passives {
            if let engine::Passive::AutoCast { action, .. }
            | engine::Passive::CastWhenHit { action, .. } = passive
                && !self.world.actions.contains_key(action)
            {
                self.report(format!("{owner}: sets off unknown action `{action}`"));
            }
        }
    }

    /// Each piece is of the kind its slot takes, at a level a hero reaches,
    /// and some monster drops it; a weapon has some Atk and some M.Atk
    /// (every weapon serves both builds, if only a little); what it sets off
    /// and carves from foes exists.
    fn equipment(&mut self) {
        let dropped: BTreeSet<&EquipmentId> = self
            .world
            .map
            .monsters
            .values()
            .flat_map(|monster| monster.equipment_drops.iter().map(|drop| &drop.id))
            .collect();
        for (id, piece) in &self.world.map.equipment {
            // Every piece can be hunted, even one a shop sells or a hero
            // starts with.
            if !dropped.contains(id) {
                self.report(format!("equipment `{id}`: no monster drops it"));
            }
            let fits = match piece.slot {
                Slot::RightHand => piece.weapon.is_some() && piece.armor.is_none(),
                Slot::LeftHand => piece.shield.is_some(),
                slot if slot.is_armor() => piece.armor.is_some(),
                _ => piece.weapon.is_none() && piece.armor.is_none() && piece.shield.is_none(),
            };
            if !fits {
                self.report(format!("equipment `{id}`: not of the kind its slot takes"));
            }
            self.passive_actions(&format!("equipment `{id}`"), &piece.bonus.passives);
            self.bounties(&format!("equipment `{id}`"), &piece.bonus.bounties);
            if piece.weapon.is_some() && (piece.attack == 0 || piece.magic_attack == 0) {
                self.report(format!(
                    "equipment `{id}`: a weapon needs both attack and magicAttack"
                ));
            }
            if piece.level == 0 || piece.level > MAX_LEVEL {
                self.report(format!(
                    "equipment `{id}`: level {} is out of 1..=99",
                    piece.level
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use engine::{ActionCategory, ActionDef, ActionId, Effect, TargetRule};

    use super::*;
    use crate::test_world::world;

    #[test]
    fn a_piece_no_monster_drops_is_a_problem() {
        let mut world = (*world()).clone();
        for monster in world.map.monsters.values_mut() {
            monster.equipment_drops.clear();
        }
        let found = problems(&world);
        assert_ne!(world.map.equipment.len(), 0);
        assert!(
            world
                .map
                .equipment
                .keys()
                .all(|id| found.contains(&format!("equipment `{id}`: no monster drops it")))
        );
    }

    #[test]
    fn a_monster_without_a_race_is_a_problem() {
        let mut world = (*world()).clone();
        let monster = world.map.monsters.values_mut().next().unwrap();
        monster.battle.race = None;
        assert!(
            problems(&world)
                .iter()
                .any(|p| p.contains("a monster needs a race"))
        );
    }

    #[test]
    fn a_set_of_one_piece_or_of_unknown_pieces_is_a_problem() {
        let mut world = (*world()).clone();
        world.map.sets.insert(
            SetId::new("lonely"),
            crate::def::SetDef {
                pieces: vec![EquipmentId::new("sword"), EquipmentId::new("nothing")],
                bonus: crate::def::GearBonus::default(),
            },
        );
        world.map.sets.insert(
            SetId::new("other"),
            crate::def::SetDef {
                pieces: vec![EquipmentId::new("sword")],
                bonus: crate::def::GearBonus::default(),
            },
        );
        let found = problems(&world);
        assert!(found.iter().any(|p| p.contains("unknown piece `nothing`")));
        assert!(found.iter().any(|p| p.contains("needs two pieces")));
        assert!(found.iter().any(|p| p.contains("already in set")));
    }

    #[test]
    fn a_weapon_without_magic_attack_is_a_problem() {
        let mut world = (*world()).clone();
        let weapon = world
            .map
            .equipment
            .values_mut()
            .find(|piece| piece.weapon.is_some())
            .unwrap();
        weapon.magic_attack = 0;
        assert!(
            problems(&world)
                .iter()
                .any(|p| p.contains("needs both attack and magicAttack"))
        );
    }

    #[test]
    fn monsters_on_a_trail_to_a_place_to_rest_are_a_problem() {
        let mut world = (*world()).clone();
        let instance = world
            .map
            .instances
            .values_mut()
            .find(|i| !i.trails.is_empty())
            .unwrap();
        let trail = instance.trails[0].clone();
        instance.nodes.get_mut(&trail.a).unwrap().kind = NodeKind::Temple;
        instance.trails[0].chance = 30;
        assert!(
            problems(&world)
                .iter()
                .any(|p| p.contains("is a place to rest")),
            "{:?}",
            problems(&world)
        );
    }

    #[test]
    fn an_action_too_expensive_for_its_user_is_a_problem() {
        let mut world = (*world()).clone();
        let blast = ActionId::new("blast");
        world.actions.insert(
            blast.clone(),
            ActionDef {
                category: ActionCategory::Magic,
                target: TargetRule::SingleEnemy,
                mp_cost: 50,
                mp_per_target: false,
                also: None,
                melee: false,
                hits: 1,
                secondary: None,
                shape: engine::Shape::default(),
                effect: Effect::MagicalDamage {
                    power: 8,
                    element: None,
                },
            },
        );
        for monster in world.map.monsters.values_mut() {
            monster.battle.actions.push(blast.clone());
        }

        let found = problems(&world);

        assert!(
            found
                .iter()
                .any(|p| p.contains("`blast` costs 50 MP, but it has 1"))
        );
        let clean = problems(&crate::test_world::world());
        assert!(!clean.iter().any(|p| p.contains(" MP")), "{clean:?}");
    }
}
