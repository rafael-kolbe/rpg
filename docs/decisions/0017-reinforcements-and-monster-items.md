# 0017 — Monsters call reinforcements and carry their own items

- **Status:** accepted
- **Date:** 2026-11-22

## Context

The goblin camp's boss, Grosk Dente-Quebrado, should call goblins into the
fight one at a time, take a single dose of his own Healing Pills when hurt, and sweep
the whole party only once he stands alone. The engine had no way to add a
combatant mid-battle, a monster using an item would have drawn from the
party's bag, and a script rule held on one condition only.

## Decision

- **`Effect::Summon { form, upTo }`** (target: the user): the encounter's
  form `form` (a monster id, gathered by `World::forms_for` like Reanimate's)
  joins the user's side at full HP while fewer than `upTo` of that side
  stand. It takes the place of the first fallen ally, so the formation keeps
  its shape; with none fallen it gets a new place, within `MAX_PER_SIDE`.
  With no room the action has no eligible target: the AI skips the rule and
  a queued call fails. A `Summoned` event reports it.
- Called creatures give **no rewards**: XP, Kalds and drops come from the
  monsters the battle started with (the saved battle's list), so a boss
  cannot be farmed.
- **`CombatantSetup.items`**: an enemy carries items for its own use; the
  party keeps sharing the encounter's `inventory` (Grosk carries one dose
  of Healing Pills, a consumable only he has). Item commands of an enemy
  take from (and refund to) its own items. Party members cannot carry any.
- **Quest items** (`content/world/quest-items.json`, `QuestItemId`) are a
  world concept, not a battle item: the party carries them until a scene
  takes them (`take_quest_item`), they never enter a battle and cannot be
  used or sold. A monster lists the ones it always leaves (`questItems`).
  Grosk leaves the quest item Healing Pills, which Lyra hands to Garrick: a
  separate id kind from his consumable, so nothing about the quest item can
  leak into the pills he drinks.
- A summon can bring several at once (`count`, default 1), each within
  `upTo`; Grosk's **Horde Roar** brings three goblins, once per battle (script
  condition **`once`**: the actor has not used the rule's action yet). His
  old War Cry (Haste) made him too strong; the Sewer Troll keeps that one.
- Script conditions gained **`alone`** (no other ally standing) and
  **`all_of`** (every listed condition holds); `every_few_actions` works
  inside `all_of`.

## Consequences

- A side can grow during a battle; the client lays out whatever the state
  holds, so a new place reflows the formation once.
- Grosk's script (in `content/world/monsters.json`) is data only: heal,
  call, sweep, then his old rules.
