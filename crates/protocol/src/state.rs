//! The battle as the client sees it: everything the battle screen draws.
//!
//! Built from an [`engine::Battle`] by the server after every change. The
//! client renders it as-is; it never recomputes rules.

use std::collections::BTreeMap;

use engine::{
    ATB_FULL, ActionCategory, ActionId, AnnouncedIntent, Battle, CombatantId, Effect, Element,
    ItemId, MenuOrder, Opening, Outcome, Side, Size, StatusKind, StatusTimer, TargetRule,
    TurnState,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use world::{HeroId, MonsterId};

use crate::messages::{CustomBattle, TimeMode};

/// Snapshot of a running battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BattleState {
    /// Ticks elapsed (100 ms each).
    pub tick: u32,
    /// Set once the battle ended.
    pub outcome: Option<Outcome>,
    /// How it opened (an ambush is announced at the start).
    pub opening: Opening,
    /// Every combatant, party first.
    pub combatants: Vec<CombatantState>,
    /// Items left in the party inventory, in id order.
    pub inventory: Vec<InventoryEntry>,
    /// Active or Wait mode.
    pub time_mode: TimeMode,
    /// Battle speed in percent (100 = real time).
    pub speed_percent: u16,
    /// Stopped by the sandbox debug tools.
    pub paused: bool,
    /// An escape on offer: what is said, and the tick it closes at.
    pub escape: Option<EscapeState>,
    /// A line said in battle, waiting to be read (time stands still).
    pub line: Option<LineState>,
}

/// A line said in battle ([`engine::Battle::line`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LineState {
    /// Who says it.
    pub speaker: CombatantId,
    /// Fluent message id of the line.
    pub message: String,
}

/// An escape on offer ([`engine::Battle::escape`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EscapeState {
    /// Fluent message id of what is said.
    pub message: String,
    /// Ticks left before it closes (its own clock: it runs while Wait holds
    /// the battle too).
    pub ticks_left: u32,
}

/// One combatant on the battle screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CombatantState {
    /// Position in the battle.
    pub id: CombatantId,
    /// Side it fights on.
    pub side: Side,
    /// Fluent message id of its name.
    pub name: String,
    /// Level.
    pub level: u8,
    /// Current HP.
    pub hp: u32,
    /// Max HP.
    pub max_hp: u32,
    /// Current MP.
    pub mp: u16,
    /// Max MP.
    pub max_mp: u16,
    /// ATB gauge, `0..=atbFull`.
    pub atb: u32,
    /// Value of a full gauge.
    pub atb_full: u32,
    /// Turn cycle.
    pub turn: TurnState,
    /// Active statuses.
    pub statuses: Vec<StatusState>,
    /// Ran off (a thief with its loot): out of the battle.
    pub fled: bool,
    /// Commands come from the player.
    pub player_controlled: bool,
    /// What kind of foe it is (a hero is common).
    pub rank: engine::MonsterRank,
    /// Called into the battle by another: no experience, no loot.
    pub summoned: bool,
    /// Its coming action and who it will hit, shown while its gauge
    /// charges: the AI's intent, or the command the player gave.
    pub intent: Option<AnnouncedIntent>,
    /// What its Attack command does.
    pub attack: ActionId,
    /// Spells and abilities it knows.
    pub actions: Vec<ActionId>,
    /// What analyzing it revealed: only a foe under Analyzed has it.
    pub analysis: Option<Analysis>,
}

/// What an analyzed foe shows beside its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Analysis {
    /// Its element; none for Neutral.
    pub element: Option<Element>,
    /// That element's level, 1 to 4.
    pub element_level: u8,
    /// Its body size.
    pub size: Size,
}

/// An inventory line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InventoryEntry {
    /// The item.
    pub item: ItemId,
    /// How many are left.
    pub count: u16,
}

/// What the command menu needs to know about actions and items. Sent once
/// per battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Catalog {
    /// Actions known by anyone in the battle (and those items perform).
    pub actions: BTreeMap<ActionId, ActionInfo>,
    /// Items in the inventory.
    pub items: BTreeMap<ItemId, ItemInfo>,
    /// Where spells, technics and items sit in the menus.
    pub menu: MenuOrder,
}

/// The menu-relevant part of an action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActionInfo {
    /// Command family.
    pub category: ActionCategory,
    /// Who it can be aimed at.
    pub target: TargetRule,
    /// MP cost.
    pub mp_cost: u16,
    /// Aimed at knocked-out allies (revival).
    pub targets_knocked_out: bool,
    /// Element of its damage and its level, if any (picks its sound and
    /// visual).
    pub element: Option<Element>,
    /// Whether the MP cost is paid once per target reached.
    pub mp_per_target: bool,
    /// A close-range blow: a flying target is out of its reach.
    pub melee: bool,
    /// The fixed numbers of its description, by Fluent argument name:
    /// `amount` (HP or MP restored), `percent` (HP of a revival), `seconds`
    /// (how long a status lasts).
    pub numbers: BTreeMap<String, u32>,
    /// What the hero's chosen traits changed from the skill's level 1, each
    /// number once and summed ([`MODIFIERS`]): `power`, `targets`, `hits`,
    /// `mp`, `critical` (a technic's), `echo` (a spell's), `percent`,
    /// `seconds`, `amount`, `statuses`. Empty for anything else.
    pub modifiers: BTreeMap<String, i32>,
}

/// The numbers a trait can change, as [`ActionInfo::modifiers`] names them.
pub const MODIFIERS: [&str; 10] = [
    "power", "targets", "hits", "mp", "critical", "echo", "percent", "seconds", "amount",
    "statuses",
];

/// What `own` (a hero's version of a skill) changed from `base`.
fn modifiers_of(own: &engine::ActionDef, base: &engine::ActionDef) -> BTreeMap<String, i32> {
    let numbers = |def: &engine::ActionDef| {
        let mut numbers = numbers_of_action(def);
        numbers.insert("targets".to_owned(), u32::from(def.shape.extra_targets));
        let critical = if def.category == ActionCategory::Magic {
            "echo"
        } else {
            "critical"
        };
        numbers.insert(critical.to_owned(), u32::from(def.shape.critical_bonus));
        numbers
    };
    let (own, base) = (numbers(own), numbers(base));
    MODIFIERS
        .iter()
        .filter_map(|&name| {
            let now = i64::from(own.get(name).copied().unwrap_or(0));
            let was = i64::from(base.get(name).copied().unwrap_or(0));
            let change = i32::try_from(now - was).unwrap_or(0);
            (change != 0).then(|| (name.to_owned(), change))
        })
        .collect()
}

/// The menu-relevant part of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemInfo {
    /// The action it performs.
    pub action: ActionId,
}

/// One status on a combatant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatusState {
    /// Which status.
    pub kind: StatusKind,
    /// Hurts its bearer (drawn in red).
    pub harmful: bool,
    /// Time left; `None` for statuses that end on an event.
    pub timer: Option<StatusTimer>,
    /// Charges left, on the statuses that count them (Sacred Veil, Impetus).
    #[ts(optional)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<u16>,
}

/// Body of `GET /api/sandbox`: the scenarios, and what the setup screen
/// can put in a battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SandboxList {
    /// Scenario names (file names without `.json`), sorted.
    pub scenarios: Vec<String>,
    /// Campaign scenarios as the setup screen starts them, by name.
    pub campaign: BTreeMap<String, CustomBattle>,
    /// Every hero of the campaign.
    pub heroes: Vec<HeroId>,
    /// Every monster of the campaign, with its fixed level.
    pub monsters: Vec<SandboxMonster>,
    /// Every item.
    pub items: Vec<ItemId>,
    /// Most combatants a side may have.
    pub max_per_side: u8,
}

/// A monster the setup screen offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SandboxMonster {
    /// Which monster.
    pub id: MonsterId,
    /// Its level (fixed).
    pub level: u8,
}

impl BattleState {
    /// Snapshot of `battle` with the session's time settings.
    #[must_use]
    pub fn of(battle: &Battle, time_mode: TimeMode, speed_percent: u16, paused: bool) -> Self {
        let combatants = battle
            .combatants()
            .iter()
            .map(|c| CombatantState {
                id: c.id(),
                side: c.side(),
                name: c.name().to_owned(),
                level: c.stats().level,
                hp: c.hp(),
                max_hp: c.stats().max_hp,
                mp: c.mp(),
                max_mp: c.stats().max_mp,
                atb: c.atb(),
                atb_full: ATB_FULL,
                turn: c.state(),
                statuses: c
                    .statuses()
                    .map(|(kind, timer)| StatusState {
                        kind,
                        harmful: kind.is_harmful(),
                        timer,
                        charges: c.charges(kind),
                    })
                    .collect(),
                fled: c.has_fled(),
                player_controlled: c.is_player_controlled(),
                rank: c.rank(),
                summoned: c.summoned(),
                intent: battle.announced_intent(c.id()),
                attack: c.attack_action().clone(),
                actions: c.known_actions().to_vec(),
                analysis: (c.side() == Side::Enemies && c.has_status(StatusKind::Analyzed)).then(
                    || {
                        let attunement = c.attunement();
                        Analysis {
                            element: attunement.kind,
                            element_level: attunement.level.get(),
                            size: c.size(),
                        }
                    },
                ),
            })
            .collect();
        let inventory = battle
            .inventory()
            .iter()
            .map(|(item, &count)| InventoryEntry {
                item: item.clone(),
                count,
            })
            .collect();
        Self {
            tick: battle.tick(),
            outcome: battle.outcome(),
            opening: battle.opening(),
            combatants,
            inventory,
            time_mode,
            speed_percent,
            paused,
            line: battle.line().map(|line| LineState {
                speaker: line.speaker,
                message: line.message.clone(),
            }),
            escape: battle.escape_window().map(|window| EscapeState {
                message: window.message.clone(),
                ticks_left: window.ticks_left,
            }),
        }
    }
}

/// The numbers an action's description shows: its effect's, then its second
/// effect's for what the first lacks (a strike that also paralyzes shows how
/// long the paralysis lasts); what both have, the second shows as
/// `also<Name>` (a tonic's MP beside its HP: `alsoAmount`, `alsoUpTo`).
pub(crate) fn numbers_of_action(def: &engine::ActionDef) -> BTreeMap<String, u32> {
    let own_side = def.target.on_own_side();
    let mut numbers = numbers_of(&def.effect, own_side);
    if let Some(also) = def.also.as_deref() {
        let own: Vec<String> = numbers.keys().cloned().collect();
        for (name, value) in numbers_of(also, own_side) {
            numbers.entry(name.clone()).or_insert(value);
            if own.contains(&name) {
                let mut chars = name.chars();
                let capital: String = chars
                    .next()
                    .map(|c| c.to_ascii_uppercase())
                    .into_iter()
                    .chain(chars)
                    .collect();
                numbers.insert(format!("also{capital}"), value);
            }
        }
    }
    let mut put = |name: &str, value: u32| {
        numbers.insert(name.to_owned(), value);
    };
    put("mp", u32::from(def.mp_cost));
    put("hits", u32::from(def.hits));
    let shape = &def.shape;
    for (name, value) in [
        ("percent", shape.ignore_defense),
        ("percent", shape.gauge_after),
        ("percent", shape.weakness_bonus),
        ("per", shape.mastery_power),
    ] {
        if value > 0 {
            put(name, u32::from(value));
        }
    }
    numbers
}

/// The fixed numbers of an effect, for its description: `power`,
/// `seconds`, `amount`, `statuses`, and what a status carries (`percent`
/// for a chance on a foe or a buff's strength, `burn`, `share`, `drain`,
/// `points`).
fn numbers_of(effect: &Effect, own_side: bool) -> BTreeMap<String, u32> {
    let seconds = |ticks: u16| u32::from(ticks) * engine::TICK_MS / 1000;
    let mut pairs: Vec<(&str, u32)> = Vec::new();
    match effect {
        Effect::RestoreHp { amount, up_to } | Effect::RestoreMp { amount, up_to } => {
            let (least, most) = engine::restore_range(*amount, *up_to);
            pairs.push(("amount", u32::from(least)));
            pairs.push(("upTo", u32::from(most)));
        }
        Effect::DrainMp { amount } | Effect::GiveMp { amount } => {
            pairs.push(("amount", u32::from(*amount)));
        }
        Effect::Revive { hp_percent } => pairs.push(("percent", u32::from(*hp_percent))),
        Effect::Steal { chance } => pairs.push(("percent", u32::from(*chance))),
        Effect::PhysicalDamage { power, .. }
        | Effect::MagicalDamage { power, .. }
        | Effect::Heal { power } => pairs.push(("power", u32::from(*power))),
        Effect::ApplyStatus {
            status,
            duration_ticks,
            accuracy,
            potency,
        } => {
            if let Some(ticks) = duration_ticks {
                pairs.push(("seconds", seconds(*ticks)));
            }
            let potency = u32::from(*potency);
            let carried = match status {
                StatusKind::Burn => Some("burn"),
                StatusKind::ShadowBind => Some("share"),
                StatusKind::Aegis | StatusKind::ArcaneBarrier => Some("drain"),
                StatusKind::Blessing | StatusKind::MindElevation => Some("points"),
                _ => None,
            };
            if let Some(name) = carried {
                pairs.push((name, potency));
            }
            match status {
                StatusKind::Aegis => pairs.push(("percent", 40)),
                StatusKind::ElementalSeal => pairs.push(("percent", potency)),
                StatusKind::ArcaneBarrier => pairs.push(("percent", 50)),
                _ if own_side => pairs.push(("percent", potency)),
                _ => pairs.push(("percent", u32::from(*accuracy))),
            }
        }
        Effect::ApplyRandomStatuses {
            count,
            duration_ticks,
            accuracy,
            ..
        } => {
            pairs.push(("statuses", u32::from(*count)));
            pairs.push(("seconds", seconds(*duration_ticks)));
            pairs.push(("percent", u32::from(*accuracy)));
        }
        Effect::Dispel { accuracy, .. } => pairs.push(("percent", u32::from(*accuracy))),
        _ => {}
    }
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

impl Catalog {
    /// Every action and item a combatant of `battle` may use, and the menu
    /// layout.
    #[must_use]
    pub fn of(battle: &Battle, menu: &MenuOrder) -> Self {
        let mut actions = BTreeMap::new();
        let info = |def: &engine::ActionDef, base: Option<&engine::ActionDef>| ActionInfo {
            category: def.category,
            target: def.target,
            mp_cost: def.mp_cost,
            targets_knocked_out: def.effect.targets_knocked_out(),
            element: def.effect.element(),
            mp_per_target: def.mp_per_target,
            melee: def.melee,
            numbers: numbers_of_action(def),
            modifiers: base.map_or_else(BTreeMap::new, |base| modifiers_of(def, base)),
        };
        // The party comes first: a hero's own version of a skill (its level
        // and choices) is what its menu shows.
        for c in battle.combatants() {
            for id in std::iter::once(c.attack_action()).chain(c.known_actions()) {
                if let Some(def) = battle.def_of(c.id(), id) {
                    actions
                        .entry(id.clone())
                        .or_insert_with(|| info(def, battle.action(id)));
                }
            }
        }
        let mut add = |id: &ActionId| {
            if let Some(def) = battle.action(id) {
                actions.entry(id.clone()).or_insert_with(|| info(def, None));
            }
        };

        let mut items = BTreeMap::new();
        for id in battle.inventory().keys() {
            if let Some(item) = battle.item(id) {
                add(&item.action);
                items.insert(
                    id.clone(),
                    ItemInfo {
                        action: item.action.clone(),
                    },
                );
            }
        }
        Self {
            actions,
            items,
            menu: menu.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traits_show_as_summed_changes_from_level_one() {
        let base: engine::ActionDef = serde_json::from_str(
            r#"{"category": "technic", "target": "single_enemy", "mpCost": 10,
                "effect": {"type": "physical_damage", "power": 24}}"#,
        )
        .unwrap();
        let mut own = base.clone();
        own.mp_cost = 7;
        own.shape.extra_targets = 1;
        own.shape.critical_bonus = 20;
        if let Effect::PhysicalDamage { power, .. } = &mut own.effect {
            *power = 32;
        }

        let changes = modifiers_of(&own, &base);

        assert_eq!(
            changes,
            BTreeMap::from([
                ("critical".to_owned(), 20),
                ("mp".to_owned(), -3),
                ("power".to_owned(), 8),
                ("targets".to_owned(), 1),
            ])
        );
    }

    #[test]
    fn a_second_effect_shows_what_both_have_as_also() {
        let tonic: engine::ActionDef = serde_json::from_str(
            r#"{"category": "item", "target": "single_ally",
                "effect": {"type": "restore_hp", "amount": 300, "upTo": 400},
                "also": {"type": "restore_mp", "amount": 30, "upTo": 45}}"#,
        )
        .unwrap();

        let numbers = numbers_of_action(&tonic);

        assert_eq!(numbers["amount"], 300);
        assert_eq!(numbers["upTo"], 400);
        assert_eq!(numbers["alsoAmount"], 30);
        assert_eq!(numbers["alsoUpTo"], 45);
    }

    #[test]
    fn statuses_serialize_in_snake_case() {
        let json = serde_json::to_string(&StatusKind::MagicBarrier).unwrap();

        assert_eq!(json, "\"magic_barrier\"");
    }
}
