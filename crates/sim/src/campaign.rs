//! A bot that plays the campaign's first arc from a new game to its last
//! scene, with the engine fighting every battle for the party. If the bot
//! can finish, a player can; its report (levels, defeats, battle time)
//! is the balancing tool for the arc.
//!
//! The bot follows a fixed route of objectives (`ROUTE`). It walks with
//! the world's own trails, buys potions and better gear, and after a Game
//! Over (back at the last auto save) grinds a few battles nearby before
//! trying again.

use std::collections::{BTreeMap, VecDeque};
use std::fmt::Write as _;
use std::sync::Arc;

use anyhow::{Context, bail};
use engine::{Battle, ItemId, Outcome, PartyControl, Side};
use world::def::{Condition, NodeKind, Slot};
use world::view::SceneView;
use world::{
    BattleOrder, EquipmentId, Flag, Game, GameCommand, GameMode, NodeId, Position, Progress, Save,
    ShopGood, World,
};

/// Ticks after which a battle counts as lost (10 minutes).
const MAX_BATTLE_TICKS: u32 = 6000;
/// Tries per objective before the arc counts as unbeatable.
const MAX_TRIES: u32 = 12;
/// Wins to grind after a defeat.
const GRIND_WINS: u32 = 4;
/// Kalds a gear purchase leaves for potions, beyond a night at the inn.
const GEAR_RESERVE: u32 = 400;

/// A party member's name, for the log.
fn state_name(game: &Game, hero: usize) -> String {
    game.save()
        .party
        .get(hero)
        .map_or_else(String::new, |h| h.hero.to_string())
}

/// What to do at a node.
#[derive(Debug, Clone, Copy)]
enum Goal {
    /// Walk there (its arrival scene plays).
    Visit,
    /// Walk there and interact (talk, open, fight, rest, take the exit).
    Use,
    /// Walk there and shop.
    Shop,
    /// Walk back and forth from there, fighting, until the story sets the
    /// flag (a mission's scene on the way).
    HuntUntil(&'static str),
    /// Walk back and forth from there, fighting, until every hero who takes
    /// orders reaches the level: a player training before a boss.
    TrainTo(u8),
    /// Gather there (each try is a fight) until the story sets the flag.
    GatherUntil(&'static str),
}

/// Chapter 1 (`STORY.md`), in order: instance, node, goal.
const ROUTE: &[(&str, &str, Goal)] = &[
    ("brookhollow", "north-road", Goal::Use),
    ("burrowood", "hollow", Goal::Use),
    ("burrowood", "brook-bank", Goal::Use),
    ("burrowood", "old-stump", Goal::Use),
    ("burrowood", "clearing", Goal::Visit),
    ("burrowood", "fork", Goal::TrainTo(6)),
    ("burrowood", "spring", Goal::Use),
    ("burrowood", "camp", Goal::Use),
    ("burrowood", "north-edge", Goal::Use),
    ("valcrest", "army-post", Goal::Visit),
    ("valcrest", "apothecary", Goal::Shop),
    ("valcrest", "arsenal", Goal::Shop),
    ("valcrest", "inn", Goal::Use),
    ("valcrest", "guild", Goal::Visit),
    (
        "valcrest-sewer-1",
        "landing",
        Goal::HuntUntil("squad-formed"),
    ),
    ("valcrest-sewer-1", "storage", Goal::Use),
    ("valcrest-sewer-1", "overflow", Goal::Use),
    ("valcrest-sewer-1", "junction", Goal::TrainTo(8)),
    ("valcrest-sewer-1", "maintenance", Goal::Use),
    ("valcrest-sewer-1", "slime-trail", Goal::Visit),
    ("valcrest-sewer-1", "torn-grate", Goal::Visit),
    ("valcrest-sewer-1", "drip-room", Goal::Use),
    ("valcrest-sewer-1", "stairs-down", Goal::Use),
    ("valcrest-sewer-2", "maintenance", Goal::Use),
    ("valcrest-sewer-2", "pump-room", Goal::Use),
    ("valcrest-sewer-2", "flooded-gallery", Goal::Use),
    ("valcrest-sewer-2", "deep-3", Goal::TrainTo(10)),
    ("valcrest-sewer-2", "maintenance", Goal::Use),
    ("valcrest-sewer-2", "hall", Goal::Visit),
    // Scenes 15–21: Delia's advice, the Plains with the Ashby siblings, the
    // Water Elemental (the bot takes the escape), the night, the hunt.
    // Technics cost MP: the Plains have no shop, so the bag is filled first.
    ("valcrest", "apothecary", Goal::Shop),
    ("valcrest", "guild", Goal::Use),
    ("valcrest", "west-gate", Goal::Use),
    ("valcrest-plains", "river-ford", Goal::Visit),
    ("valcrest-plains", "reed-bank", Goal::TrainTo(16)),
    (
        "valcrest-plains",
        "herb-bank",
        Goal::GatherUntil("herb-quest-done"),
    ),
    (
        "valcrest-plains",
        "reed-bank",
        Goal::HuntUntil("crocodile-hunt-done"),
    ),
    ("valcrest-plains", "wayside-shrine", Goal::Use),
    // The Water Elemental waits on the river path: no auto save before it,
    // so a defeat sends the party back and it walks there again.
    ("valcrest-plains", "riverside-path", Goal::Visit),
    ("valcrest-plains", "city-gate", Goal::Visit),
    ("valcrest", "guild", Goal::Use),
    ("valcrest", "guild", Goal::Use),
];

/// The flag the chapter's last scene sets.
const ARC_COMPLETE: &str = "harpy-hunt";

/// How a run went.
#[derive(Debug, Clone, Default)]
pub(crate) struct Report {
    /// Battles fought.
    pub(crate) battles: u32,
    /// Battles lost.
    pub(crate) defeats: u32,
    /// Battle time, in ticks.
    pub(crate) battle_ticks: u64,
    /// Party levels when each instance was first entered.
    pub(crate) levels: Vec<(String, Vec<u8>)>,
    /// Defeats per objective (`instance/node`), when any.
    pub(crate) hard_spots: BTreeMap<String, u32>,
}

impl Report {
    /// Readable summary.
    pub(crate) fn describe(&self) -> String {
        let mut out = String::new();
        let minutes = self.battle_ticks * u64::from(engine::TICK_MS) / 60_000;
        let _ = writeln!(
            out,
            "{} battles, {} defeats, {minutes} min of battle",
            self.battles, self.defeats
        );
        for (instance, levels) in &self.levels {
            let _ = writeln!(out, "  entering {instance:<12} levels {levels:?}");
        }
        for (spot, defeats) in &self.hard_spots {
            let _ = writeln!(out, "  defeats at {spot}: {defeats}");
        }
        out
    }
}

/// One move on the way somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    /// Walk a trail to this node.
    Move(NodeId),
    /// Take the exit the bot stands on.
    Exit,
}

/// Why walking stopped early.
enum Stop {
    /// The party lost a battle and is back at the last auto save.
    Defeated,
}

struct Bot {
    world: Arc<World>,
    game: Game,
    report: Report,
    log: bool,
    /// Walking to rest: the way keeps off places where a scene waits (a
    /// boss ambush), like a player who will not meet it drained.
    wary: bool,
}

/// Plays the arc with `seed`. Fails when the bot gets stuck or keeps losing.
pub(crate) fn play(world: Arc<World>, seed: u64, log: bool) -> anyhow::Result<Report> {
    let save = Save::new(&world, seed);
    let game = Game::new(
        Arc::clone(&world),
        GameMode::Campaign,
        Progress::new(&world),
        save,
    );
    let mut bot = Bot {
        world,
        game,
        report: Report::default(),
        wary: false,
        log,
    };
    bot.settle()?;
    let mut entered = String::new();
    let mut step = 0;
    let mut rewinds = 0;
    while let Some(&(instance, node, goal)) = ROUTE.get(step) {
        if instance != entered {
            instance.clone_into(&mut entered);
            let levels = bot.game.save().party.iter().map(|h| h.level).collect();
            bot.report.levels.push((entered.clone(), levels));
        }
        bot.objective(instance, node, goal)
            .with_context(|| format!("objective {instance}/{node}"))?;
        step += 1;
        // A Game Over far from the last auto save took back a mission done
        // earlier on the route: go back and do it again, like a player.
        if let Some(lost) = bot.first_mission_lost(step) {
            rewinds += 1;
            if rewinds > MAX_TRIES {
                bail!("the story keeps sending the party back");
            }
            bot.say(&format!(
                "  back to {}: the defeat took it back",
                ROUTE[lost].1
            ));
            step = lost;
        }
    }
    if !bot.game.progress().has(&Flag::new(ARC_COMPLETE)) {
        bail!("the route ended without `{ARC_COMPLETE}`");
    }
    let levels = bot.game.save().party.iter().map(|h| h.level).collect();
    bot.report.levels.push(("(end)".to_owned(), levels));
    Ok(bot.report)
}

impl Bot {
    /// The first route step before `step` whose mission flag the game no
    /// longer has (a Game Over went back past it).
    fn first_mission_lost(&self, step: usize) -> Option<usize> {
        ROUTE[..step].iter().position(|&(_, _, goal)| match goal {
            Goal::HuntUntil(flag) | Goal::GatherUntil(flag) => {
                !self.game.progress().has(&Flag::new(flag))
            }
            _ => false,
        })
    }

    fn say(&self, line: &str) {
        if self.log {
            println!("{line}");
        }
    }

    fn here(&self) -> Position {
        self.game.save().position
    }

    fn objective(&mut self, instance: &str, node: &str, goal: Goal) -> anyhow::Result<()> {
        if self.log {
            let view = self.game.view();
            let party: Vec<_> = view
                .party
                .iter()
                .map(|h| {
                    format!(
                        "{} L{} {}/{} atk {} def {}",
                        h.hero, h.level, h.hp, h.max_hp, h.stats.attack, h.stats.defense
                    )
                })
                .collect();
            println!(
                "{instance}/{node}: {party:?}, {} kalds, {:?}",
                view.kalds, view.inventory
            );
        }
        let target = Position {
            instance: world::InstanceId::new(instance),
            node: NodeId::new(node),
        };
        for _ in 0..MAX_TRIES {
            match self.attempt(&target, goal)? {
                Ok(()) => {
                    // Chests and gifts may hold better gear.
                    return self.equip_best();
                }
                Err(Stop::Defeated) => {
                    *self
                        .report
                        .hard_spots
                        .entry(format!("{instance}/{node}"))
                        .or_insert(0) += 1;
                    self.grind()?;
                }
            }
        }
        bail!("lost {MAX_TRIES} times")
    }

    fn attempt(&mut self, target: &Position, goal: Goal) -> anyhow::Result<Result<(), Stop>> {
        self.spend_mastery();
        self.rest_when_hurt()?;
        // Resting may have walked into a scene that took the party past this
        // place (out of town, into an area the story locks): it is skipped.
        if self.here() != *target && !self.routes().contains_key(target) {
            self.say(&format!("  skipped {target:?}: the story moved on"));
            return Ok(Ok(()));
        }
        // Going to a temple to rest keeps off a waiting scene when it can.
        let to_temple = self
            .world
            .map
            .instances
            .get(&target.instance)
            .and_then(|instance| instance.nodes.get(&target.node))
            .is_some_and(|node| node.kind == NodeKind::Temple);
        self.wary = to_temple;
        let wary_way = self.routes().contains_key(target);
        self.wary = to_temple && wary_way;
        let walked = self.walk_to(target);
        self.wary = false;
        if let Err(stop) = walked? {
            return Ok(Err(stop));
        }
        if self.here() != *target {
            return Ok(Ok(()));
        }
        match goal {
            // Its scenes may start a fight (a boss ambush).
            Goal::Visit => self.settle_until_map(),
            Goal::Use => self.command(GameCommand::Interact { ambush: false }),
            Goal::Shop => {
                self.game.act(GameCommand::Interact { ambush: false })?;
                self.shop()?;
                self.game.act(GameCommand::Next)?;
                Ok(Ok(()))
            }
            Goal::HuntUntil(flag) => self.hunt_until(&Flag::new(flag)),
            Goal::TrainTo(level) => self.train_to(level),
            Goal::GatherUntil(flag) => self.gather_until(&Flag::new(flag)),
        }
    }

    // --- Mastery -------------------------------------------------------------

    /// The skills of a hero's build, in order, each with the level the step
    /// takes it to and the option chosen there.
    fn build_of(&self, hero: usize) -> Vec<(world::SkillId, u8, u8)> {
        let save = self.game.save();
        let Some(state) = save.party.get(hero) else {
            return Vec::new();
        };
        let Some(class) = self
            .world
            .map
            .heroes
            .get(&state.hero)
            .and_then(|def| self.world.map.classes.get(&def.class))
        else {
            return Vec::new();
        };
        let mut reached: BTreeMap<world::SkillId, u8> = BTreeMap::new();
        class
            .build
            .iter()
            .map(|raise| {
                let level = reached.entry(raise.skill.clone()).or_insert(0);
                *level += 1;
                (raise.skill.clone(), *level, raise.pick)
            })
            .collect()
    }

    /// Spends every hero's Mastery points in its class's build order, like a
    /// player who planned the build; it stops at the first step the points
    /// do not pay for.
    fn spend_mastery(&mut self) {
        for hero in 0..self.game.save().party.len() {
            for (skill, level, pick) in self.build_of(hero) {
                if self.game.save().party[hero].mastery.level_of(&skill) >= level {
                    continue;
                }
                let command = GameCommand::RaiseSkill {
                    hero: u8::try_from(hero).unwrap_or(u8::MAX),
                    skill: skill.clone(),
                    pick,
                };
                match self.game.act(command) {
                    Ok(_) => self.say(&format!(
                        "  {} raises {skill} to {level}",
                        state_name(&self.game, hero)
                    )),
                    Err(world::GameError::NoPoints) => break,
                    Err(_) => {}
                }
            }
        }
    }

    /// Rests at the nearest temple of this instance when the party is below
    /// half of its HP, like a player keeping its training safe.
    fn rest_when_hurt(&mut self) -> anyhow::Result<()> {
        let view = self.game.view();
        let (hp, max): (u32, u32) = view
            .party
            .iter()
            .fold((0, 0), |(hp, max), hero| (hp + hero.hp, max + hero.max_hp));
        let (mp, max_mp): (u32, u32) = view.party.iter().fold((0, 0), |(mp, max), hero| {
            (mp + u32::from(hero.mp), max + u32::from(hero.max_mp))
        });
        // Half the HP or half the MP gone: a boss may wait around the corner.
        if hp * 2 >= max && mp * 2 >= max_mp {
            return Ok(());
        }
        // The way to the temple may cross that boss: patched up first.
        self.brace()?;
        let here = self.here();
        self.wary = true;
        let routes = self.routes();
        self.wary = false;
        let Some(instance) = self.world.map.instances.get(&here.instance) else {
            return Ok(());
        };
        let temple = instance
            .nodes
            .iter()
            .filter(|(_, node)| node.kind == NodeKind::Temple)
            .map(|(id, _)| Position {
                instance: here.instance.clone(),
                node: id.clone(),
            })
            .filter_map(|position| routes.get(&position).map(|(d, _)| (*d, position)))
            .min_by_key(|(distance, _)| *distance);
        let Some((_, temple)) = temple else {
            return Ok(());
        };
        self.wary = true;
        let walked = self.walk_to(&temple);
        self.wary = false;
        if walked?.is_ok() && self.here() == temple {
            self.command(GameCommand::Interact { ambush: false })?.ok();
        }
        Ok(())
    }

    /// Fights on the trails next to here until the heroes reach `level`.
    fn train_to(&mut self, level: u8) -> anyhow::Result<Result<(), Stop>> {
        let trained = |bot: &Self| {
            bot.game
                .save()
                .party
                .iter()
                .filter(|hero| !hero.guest)
                .all(|hero| hero.level >= level)
        };
        let home = self.here();
        let next = self
            .neighbors(&home)
            .into_iter()
            .find_map(|(position, step)| matches!(step, Step::Move(_)).then_some(position))
            .context("nowhere to train")?;
        for _ in 0..500 {
            self.rest_when_hurt()?;
            if trained(self) {
                return Ok(Ok(()));
            }
            for end in [&next, &home] {
                if let Err(stop) = self.walk_to(end)? {
                    return Ok(Err(stop));
                }
            }
        }
        bail!("level {level} never came")
    }

    /// Fights on the trails next to here until the story sets `flag`.
    fn hunt_until(&mut self, flag: &Flag) -> anyhow::Result<Result<(), Stop>> {
        let home = self.here();
        let next = self
            .neighbors(&home)
            .into_iter()
            .find_map(|(position, step)| matches!(step, Step::Move(_)).then_some(position))
            .context("nowhere to hunt")?;
        for _ in 0..200 {
            self.rest_when_hurt()?;
            if self.game.progress().has(flag) {
                return Ok(Ok(()));
            }
            for end in [&next, &home] {
                if let Err(stop) = self.walk_to(end)? {
                    return Ok(Err(stop));
                }
            }
        }
        bail!("`{flag}` never came")
    }

    fn gather_until(&mut self, flag: &Flag) -> anyhow::Result<Result<(), Stop>> {
        let home = self.here();
        for _ in 0..100 {
            self.rest_when_hurt()?;
            if self.game.progress().has(flag) {
                return Ok(Ok(()));
            }
            if let Err(stop) = self.walk_to(&home)? {
                return Ok(Err(stop));
            }
            if let Err(stop) = self.command(GameCommand::Interact { ambush: false })? {
                return Ok(Err(stop));
            }
        }
        bail!("`{flag}` never came")
    }

    /// Sends a command, fights what it starts, and clears the scenes after.
    fn command(&mut self, command: GameCommand) -> anyhow::Result<Result<(), Stop>> {
        let order = self
            .game
            .act(command.clone())
            .map_err(|error| anyhow::anyhow!("{command:?} refused: {error}"))?;
        drop(command);
        if let Some(order) = order
            && let Err(stop) = self.fight(order)?
        {
            return Ok(Err(stop));
        }
        self.settle_until_map()
    }

    /// Dialogues, rewards and notices until the map shows again; fights
    /// battles they start.
    fn settle_until_map(&mut self) -> anyhow::Result<Result<(), Stop>> {
        loop {
            let order = match self.game.view().scene {
                SceneView::Map => return Ok(Ok(())),
                SceneView::Dialogue { choices, .. } if choices > 0 => {
                    self.game.act(GameCommand::Choose { index: 0 })
                }
                SceneView::Defeat | SceneView::GameOver => {
                    if let Some(order) = self.game.act(GameCommand::Next)? {
                        // A follow-up boss saved with its battle: fight again.
                        let _retry: Result<(), Stop> = self.fight(order)?;
                    }
                    // A scene the auto save replays (a boss ambush) waits for
                    // the next try.
                    return Ok(Err(Stop::Defeated));
                }
                SceneView::Shop { .. } | SceneView::Trainer { .. } | SceneView::Battle => {
                    bail!("unexpected scene")
                }
                SceneView::Dialogue { .. }
                | SceneView::Victory { .. }
                | SceneView::Rested
                | SceneView::Slept { .. }
                | SceneView::Paid { .. }
                | SceneView::Found { .. }
                | SceneView::Notice { .. }
                | SceneView::Thought { .. }
                | SceneView::Board { .. } => self.game.act(GameCommand::Next),
            }
            .map_err(|error| anyhow::anyhow!("scene refused: {error}"))?;
            if let Some(order) = order
                && let Err(stop) = self.fight(order)?
            {
                return Ok(Err(stop));
            }
        }
    }

    fn settle(&mut self) -> anyhow::Result<()> {
        match self.settle_until_map()? {
            Ok(()) => Ok(()),
            Err(Stop::Defeated) => bail!("defeated in an opening scene"),
        }
    }

    fn fight(&mut self, order: BattleOrder) -> anyhow::Result<Result<(), Stop>> {
        let enemies: Vec<_> = order
            .setup
            .encounter
            .enemies
            .iter()
            .map(|e| e.name.clone())
            .collect();
        // A saved gambit set for this kind of fight, like a careful player.
        let mut setup = order.setup;
        crate::gambit_sets::GambitSet::for_battle(&setup).apply(&mut setup);
        let mut battle = Battle::new(setup, order.seed, PartyControl::Ai)
            .context("the game ordered an invalid battle")?;
        while battle.outcome().is_none() && battle.tick() < MAX_BATTLE_TICKS {
            battle.step();
            // A foe that offers an escape is one the bot does not risk.
            if battle.escape_window().is_some() {
                battle.escape().context("an escape on offer was refused")?;
            }
        }
        let outcome = battle.outcome().unwrap_or(Outcome::Defeat);
        let party: Vec<_> = battle
            .combatants()
            .iter()
            .filter(|c| c.side() == Side::Party)
            .map(world::HeroAfter::of)
            .collect();
        self.report.battles += 1;
        self.report.battle_ticks += u64::from(battle.tick());
        self.say(&format!(
            "  battle vs {enemies:?}: {outcome:?} in {:.0}s, party {:?}",
            f64::from(battle.tick()) / 10.0,
            party.iter().map(|h| (h.hp, h.mp)).collect::<Vec<_>>()
        ));
        self.game
            .finish_battle(outcome, &party, battle.inventory(), &battle.fled_enemies());
        if outcome == Outcome::Defeat {
            self.report.defeats += 1;
        }
        self.settle_until_map()
    }

    // --- walking -------------------------------------------------------------

    fn holds(&self, condition: &Condition) -> bool {
        let flags = &self.game.progress().flags;
        condition.requires.iter().all(|f| flags.contains(f))
            && !condition.forbids.iter().any(|f| flags.contains(f))
    }

    /// Where one step from `from` leads: trails of its instance, and its
    /// exit when it is one.
    fn neighbors(&self, from: &Position) -> Vec<(Position, Step)> {
        let Some(instance) = self.world.map.instances.get(&from.instance) else {
            return Vec::new();
        };
        let exists = |node: &NodeId| {
            instance.nodes.get(node).is_some_and(|n| {
                self.holds(&n.when)
                    && !(self.wary && n.events.iter().any(|event| self.holds(&event.when)))
            })
        };
        let mut out = Vec::new();
        for trail in instance.trails.iter().filter(|t| self.holds(&t.when)) {
            let next = if trail.a == from.node {
                &trail.b
            } else if trail.b == from.node {
                &trail.a
            } else {
                continue;
            };
            if exists(next) {
                let position = Position {
                    instance: from.instance.clone(),
                    node: next.clone(),
                };
                out.push((position, Step::Move(next.clone())));
            }
        }
        if let Some(NodeKind::Exit { to }) = instance.nodes.get(&from.node).map(|n| &n.kind) {
            out.push((to.clone(), Step::Exit));
        }
        out
    }

    /// Shortest routes from here: for every reachable position, its distance
    /// and the first step toward it.
    fn routes(&self) -> BTreeMap<Position, (u32, Option<Step>)> {
        let here = self.here();
        let mut routes = BTreeMap::from([(here.clone(), (0, None))]);
        let mut queue = VecDeque::from([here]);
        while let Some(position) = queue.pop_front() {
            let (distance, first) = routes[&position].clone();
            for (next, step) in self.neighbors(&position) {
                if routes.contains_key(&next) {
                    continue;
                }
                routes.insert(
                    next.clone(),
                    (distance + 1, Some(first.clone().unwrap_or(step))),
                );
                queue.push_back(next);
            }
        }
        routes
    }

    /// Walks to `target`. A scene that moves the party to another instance
    /// on the way (a cut to the next place of the story) ends the walk: where
    /// it was going no longer matters.
    fn walk_to(&mut self, target: &Position) -> anyhow::Result<Result<(), Stop>> {
        while &self.here() != target {
            let step = self
                .routes()
                .remove(target)
                .and_then(|(_, step)| step)
                .with_context(|| format!("no open path from {:?} to {target:?}", self.here()))?;
            let expected = self
                .neighbors(&self.here())
                .into_iter()
                .find_map(|(position, s)| (s == step).then_some(position));
            self.patch_up()?;
            let command = match step {
                Step::Move(node) => GameCommand::Move { node },
                Step::Exit => GameCommand::Interact { ambush: false },
            };
            if let Err(stop) = self.command(command)? {
                return Ok(Err(stop));
            }
            let here = self.here();
            if expected.as_ref() != Some(&here) && here.instance != target.instance {
                return Ok(Ok(()));
            }
        }
        Ok(Ok(()))
    }

    /// Drinks potions outside battle for heroes below half HP, where no
    /// temple of this instance offers a free rest instead.
    /// Drinks a potion for each hero below half of its HP and an ether for
    /// each below a third of its MP, keeping one of each for battle.
    fn brace(&mut self) -> anyhow::Result<()> {
        for index in 0..self.game.view().party.len() {
            let view = self.game.view();
            let hero = &view.party[index];
            let owned = |id: &str| view.inventory.get(&ItemId::new(id)).copied().unwrap_or(0);
            let mut drinks = Vec::new();
            if hero.hp * 2 < hero.max_hp {
                let potion = [
                    "strong-health-potion",
                    "health-potion",
                    "light-health-potion",
                ]
                .into_iter()
                .find(|&id| owned(id) > 1);
                drinks.extend(potion);
            }
            if u32::from(hero.mp) * 3 < u32::from(hero.max_mp) {
                let ether = ["mana-potion", "light-mana-potion"]
                    .into_iter()
                    .find(|&id| owned(id) > 1);
                drinks.extend(ether);
            }
            for item in drinks {
                self.game
                    .act(GameCommand::UseItem {
                        item: ItemId::new(item),
                        hero: u8::try_from(index)?,
                    })
                    .ok();
            }
        }
        Ok(())
    }

    fn patch_up(&mut self) -> anyhow::Result<()> {
        let instance_id = self.here().instance;
        let temple_near = self
            .world
            .map
            .instances
            .get(&instance_id)
            .is_some_and(|instance| {
                instance
                    .nodes
                    .values()
                    .any(|node| node.kind == NodeKind::Temple)
            });
        if temple_near {
            return Ok(());
        }
        let view = self.game.view();
        let owned = |id: &ItemId| view.inventory.get(id).copied().unwrap_or(0);
        let Some(potion) = ["health-potion", "light-health-potion"]
            .map(ItemId::new)
            .into_iter()
            .find(|id| owned(id) > 1)
        else {
            return Ok(());
        };
        for (index, hero) in view.party.iter().enumerate() {
            if hero.hp * 2 < hero.max_hp {
                let hero = u8::try_from(index)?;
                self.game
                    .act(GameCommand::UseItem {
                        item: potion.clone(),
                        hero,
                    })
                    .ok();
            }
        }
        Ok(())
    }

    /// After a defeat: wins a few battles on the nearest trail with
    /// monsters (the next one when the story sends the party back from it),
    /// then goes back to where it was (resting there when it is a temple).
    fn grind(&mut self) -> anyhow::Result<()> {
        if let Err(Stop::Defeated) = self.settle_until_map()? {
            // The replayed scene was a boss ambush, lost again.
            return Ok(());
        }
        let home = self.here();
        let routes = self.routes();
        let world = Arc::clone(&self.world);
        let mut trails: Vec<_> = world
            .map
            .instances
            .iter()
            .flat_map(|(id, instance)| {
                instance
                    .trails
                    .iter()
                    .filter(|t| t.chance > 0 && self.holds(&t.when))
                    .map(move |t| (id, t))
            })
            .filter_map(|(id, trail)| {
                let at = |node: &NodeId| Position {
                    instance: id.clone(),
                    node: node.clone(),
                };
                let (a, b) = (at(&trail.a), at(&trail.b));
                let distance = routes.get(&a)?.0.min(routes.get(&b)?.0);
                Some((distance, a, b))
            })
            .collect();
        trails.sort_by_key(|(distance, ..)| *distance);
        let mut trails = trails.into_iter();
        let (_, mut a, mut b) = trails.next().context("nowhere to grind")?;
        let start = self.report.battles - self.report.defeats;
        while self.report.battles - self.report.defeats < start + GRIND_WINS {
            let battles = self.report.battles;
            for end in [&a, &b] {
                // A defeat leaves the party on its last legs: rest first.
                self.rest_when_hurt()?;
                if let Err(Stop::Defeated) = self.walk_to(end)? {
                    self.say("  defeated while grinding");
                }
            }
            if self.report.defeats > 200 {
                bail!("grinding never ends");
            }
            // A scene sends the party back from that trail (a gate the story
            // closed): train on the next one, if any is left.
            if self.report.battles == battles {
                self.say("  nowhere to train: the story keeps the party away");
                match trails.next() {
                    Some((_, next_a, next_b)) => (a, b) = (next_a, next_b),
                    None => break,
                }
            }
        }
        self.walk_to(&home)?.ok();
        let temple = world
            .map
            .instances
            .get(&home.instance)
            .and_then(|instance| instance.nodes.get(&home.node))
            .is_some_and(|node| node.kind == NodeKind::Temple);
        if temple {
            self.command(GameCommand::Interact { ambush: false })?.ok();
        }
        Ok(())
    }

    // --- shopping and gear ---------------------------------------------------

    fn shop(&mut self) -> anyhow::Result<()> {
        let SceneView::Shop { goods, .. } = self.game.view().scene else {
            bail!("not in a shop");
        };
        // Gear first: a better piece for each hero and slot, when the purse
        // can spare it beside the inn and the potions.
        for (index, hero) in self.game.view().party.iter().enumerate() {
            // A guest keeps its own gear.
            if hero.guest {
                continue;
            }
            for slot in self.open_slots(hero) {
                let current = hero.gear.get(&slot).map_or(0, |id| self.score(id));
                let best = goods
                    .iter()
                    .filter_map(|entry| match &entry.good {
                        ShopGood::Equipment { id } => Some((id.clone(), entry.price)),
                        _ => None,
                    })
                    .filter(|(id, _)| self.wearable(index, slot, id))
                    .filter(|(id, _)| self.score(id) > current)
                    .max_by_key(|(id, _)| self.score(id));
                let spendable = self
                    .game
                    .save()
                    .kalds
                    .saturating_sub(self.priciest_inn() + GEAR_RESERVE);
                if let Some((id, price)) = best
                    && price <= spendable
                {
                    self.game.act(GameCommand::Buy {
                        good: ShopGood::Equipment { id },
                        count: 1,
                    })?;
                }
            }
        }
        self.equip_best()?;
        // Then consumables.
        for (item, wanted) in [
            ("health-potion", 8_u16),
            ("light-health-potion", 6),
            ("antidote", 3),
            ("mana-potion", 20),
            ("light-mana-potion", 10),
        ] {
            let good = ShopGood::Item {
                id: ItemId::new(item),
            };
            let Some(entry) = goods.iter().find(|entry| entry.good == good) else {
                continue;
            };
            let owned = self
                .game
                .save()
                .inventory
                .get(&ItemId::new(item))
                .copied()
                .unwrap_or(0);
            // Money for a night at the inn stays in the purse.
            let spendable = self.game.save().kalds.saturating_sub(self.priciest_inn());
            let affordable = spendable / entry.price.max(1);
            let count = wanted.saturating_sub(owned).min(u16::try_from(affordable)?);
            if count > 0 {
                self.game.act(GameCommand::Buy { good, count })?;
            }
        }
        Ok(())
    }

    /// What a night at the dearest inn of the world costs the party.
    fn priciest_inn(&self) -> u32 {
        let members = u32::try_from(self.game.save().party.len()).unwrap_or(u32::MAX);
        let price = self
            .world
            .map
            .instances
            .values()
            .flat_map(|instance| instance.nodes.values())
            .filter_map(|node| match node.kind {
                NodeKind::Inn { price } => Some(price),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        price.saturating_mul(members)
    }

    fn score(&self, id: &EquipmentId) -> u16 {
        self.world.map.equipment.get(id).map_or(0, |def| {
            // A staff is worth its M.Atk, any other weapon its Atk.
            def.attack.max(def.magic_attack)
                + def.defense
                + def.magic_defense
                + u16::from(def.evasion)
        })
    }

    /// The slots a hero fills: all but the left hand under a two-handed
    /// weapon.
    fn open_slots(&self, hero: &world::view::HeroView) -> Vec<Slot> {
        let two_handed = hero
            .gear
            .get(&Slot::RightHand)
            .and_then(|id| self.world.map.equipment.get(id))
            .and_then(|def| def.weapon)
            .is_some_and(engine::WeaponKind::two_handed);
        Slot::ALL
            .into_iter()
            .filter(|&slot| !(two_handed && slot == Slot::LeftHand))
            .collect()
    }

    /// Whether party member `index` may wear `id` in `slot` now: its class,
    /// its level.
    fn wearable(&self, index: usize, slot: Slot, id: &EquipmentId) -> bool {
        let save = self.game.save();
        let Some(state) = save.party.get(index) else {
            return false;
        };
        let class = self
            .world
            .map
            .heroes
            .get(&state.hero)
            .and_then(|def| self.world.map.classes.get(&def.class));
        self.world.map.equipment.get(id).is_some_and(|def| {
            def.slot == slot
                && def.level <= state.level
                && class.is_some_and(|class| class.gear.fits(def))
        })
    }

    /// Puts on the best piece in the bag for each hero and slot.
    fn equip_best(&mut self) -> anyhow::Result<()> {
        for (index, hero) in self.game.view().party.iter().enumerate() {
            // A guest keeps its own gear.
            if hero.guest {
                continue;
            }
            for slot in self.open_slots(hero) {
                let current = hero.gear.get(&slot).map_or(0, |id| self.score(id));
                let best = self
                    .game
                    .view()
                    .bag
                    .iter()
                    .map(|entry| entry.id.clone())
                    .filter(|id| self.wearable(index, slot, id))
                    .max_by_key(|id| self.score(id));
                if let Some(id) = best.filter(|id| self.score(id) > current) {
                    let equipped = self.game.act(GameCommand::Equip {
                        hero: u8::try_from(index)?,
                        slot,
                        id: Some(id),
                    });
                    // A two-handed weapon just taken leaves no hand for a
                    // shield: the shield stays in the bag.
                    match equipped {
                        Ok(_) | Err(world::GameError::HandsFull) => {}
                        Err(error) => return Err(error.into()),
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn the_first_arc_can_be_finished_by_the_engine() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = content::Content::load(&dir).unwrap();
        let world = Arc::new(content.load_world(&dir).unwrap());

        let report = play(world, 42, false).unwrap_or_else(|error| panic!("{error:?}"));

        assert!(report.battles > 20, "{}", report.describe());
    }
}
