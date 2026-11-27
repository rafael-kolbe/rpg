//! The battle as the client sees it: everything the battle screen draws.
//!
//! Built from an [`engine::Battle`] by the server after every change. The
//! client renders it as-is; it never recomputes rules.

use std::collections::BTreeMap;

use engine::{
    ATB_FULL, ActionCategory, ActionId, AnnouncedIntent, Battle, CombatantId, Effect, Elemental,
    ItemId, MenuOrder, Opening, Outcome, Side, StatusKind, StatusTimer, TargetRule, TurnState,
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
    /// The battle tick it closes at.
    pub until_tick: u32,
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
    /// Its coming action and who it will hit, shown while its gauge
    /// charges: the AI's intent, or the command the player gave.
    pub intent: Option<AnnouncedIntent>,
    /// What its Attack command does.
    pub attack: ActionId,
    /// Spells and abilities it knows.
    pub actions: Vec<ActionId>,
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
    pub element: Option<Elemental>,
    /// Whether the MP cost is paid once per target reached.
    pub mp_per_target: bool,
    /// A close-range blow: a flying target is out of its reach.
    pub melee: bool,
    /// The fixed numbers of its description, by Fluent argument name:
    /// `amount` (HP or MP restored), `percent` (HP of a revival), `seconds`
    /// (how long a status lasts).
    pub numbers: BTreeMap<String, u32>,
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
                    })
                    .collect(),
                fled: c.has_fled(),
                player_controlled: c.is_player_controlled(),
                intent: battle.announced_intent(c.id()),
                attack: c.attack_action().clone(),
                actions: c.known_actions().to_vec(),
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
                until_tick: window.until_tick,
            }),
        }
    }
}

/// The numbers an action's description shows: its effect's, then its second
/// effect's for what the first lacks (a strike that also paralyzes shows how
/// long the paralysis lasts).
pub(crate) fn numbers_of_action(def: &engine::ActionDef) -> BTreeMap<String, u32> {
    let mut numbers = numbers_of(&def.effect);
    if let Some(also) = def.also.as_deref() {
        for (name, value) in numbers_of(also) {
            numbers.entry(name).or_insert(value);
        }
    }
    numbers
}

/// The fixed numbers of an effect, for its description.
fn numbers_of(effect: &Effect) -> BTreeMap<String, u32> {
    let seconds =
        |ticks: &Option<u16>| ticks.map(|ticks| u32::from(ticks) * engine::TICK_MS / 1000);
    let pairs: Vec<(&str, Option<u32>)> = match effect {
        Effect::RestoreHp { amount } | Effect::RestoreMp { amount } => {
            vec![("amount", Some(u32::from(*amount)))]
        }
        Effect::Revive { hp_percent } => vec![("percent", Some(u32::from(*hp_percent)))],
        Effect::ApplyStatus { duration_ticks, .. } => vec![("seconds", seconds(duration_ticks))],
        _ => Vec::new(),
    };
    pairs
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?)))
        .collect()
}

impl Catalog {
    /// Every action and item a combatant of `battle` may use, and the menu
    /// layout.
    #[must_use]
    pub fn of(battle: &Battle, menu: &MenuOrder) -> Self {
        let mut actions = BTreeMap::new();
        let mut add = |id: &ActionId| {
            if let Some(def) = battle.action(id) {
                actions.insert(
                    id.clone(),
                    ActionInfo {
                        category: def.category,
                        target: def.target,
                        mp_cost: def.mp_cost,
                        targets_knocked_out: def.effect.targets_knocked_out(),
                        element: def.effect.element(),
                        mp_per_target: def.mp_per_target,
                        melee: def.melee,
                        numbers: numbers_of_action(def),
                    },
                );
            }
        };
        for c in battle.combatants() {
            add(c.attack_action());
            c.known_actions().iter().for_each(&mut add);
        }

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
    fn statuses_serialize_in_snake_case() {
        let json = serde_json::to_string(&StatusKind::MagicBarrier).unwrap();

        assert_eq!(json, "\"magic_barrier\"");
    }
}
