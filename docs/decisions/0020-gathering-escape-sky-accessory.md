# 0020 — Gathering, escape offers, the sky, the accessory slot

- **Status:** accepted; the accessory slot is one of eight since 0034
- **Date:** 2026-11-26

## Context

Scenes 15–21 of chapter 1 need:

- a mission that gathers herbs (each try guarded by a fight);
- rain, and a night in town;
- the Water Elemental:
  - plain attacks do not hurt it;
  - Focus strengthens its spells;
  - when it is hurt enough, the party may run, with a 15 s window while the
    battle keeps going;
- an amulet and a cape that strengthen an element, in a slot of their own;
- the Ashby siblings' hunt, which Tauryen joins halfway.

## Decision

**Engine**
- `Element::Water`; `StatusKind::Focus` (+30% magical damage dealt).
- `CombatantSetup::immune_to` lists action categories that cannot hurt it
  (the hit shows as Immune).
- `CombatantSetup::element_boost` adds % damage by element.
- `CombatantSetup::escape_offer {atHpPercent, seconds, message}`. Once the
  foe's HP falls that low, `EscapeOffered` opens a window
  (`Battle::escape_window`). `Battle::escape` ends the battle as
  `Outcome::Escaped`. The input is recorded (`PlayerInput::Escape`), so a
  resumed battle replays it. The window closes by itself (`EscapeClosed`),
  and the battle keeps running meanwhile.

**World**
- `Slot::Accessory` with `HeroState::accessory`.
  - `EquipmentDef::element_boost` turns into the hero's `element_boost`.
  - The gear's stats add up over the three slots.
- `QuestGoal::Gather` and `NodeKind::Gather {quest, min, max, encounters}`.
  - A try draws a fight, never an ambush.
  - Its yield counts only once the fight is won (`Rewards::gathered`).
  - `advance_quest` is shared with kill missions: it queues their scenes and
    completes them.
- `StoryEffect::Battle::on_escape`: running gives nothing. Heroes keep their
  wounds (a fallen one gets up with 1 HP), then these effects play.
- `StoryEffect::Sky` sets `Save::sky` (clear, rain, night and rain). The map
  draws rain and darkness over the terrain. Story gating (the town's exits
  at night) stays on flags.
- `StoryEffect::StartQuest::progress` lets a mission start with progress
  (the siblings had killed 5 of 15 crocodiles).
- `MonsterDef::equipment_drops`.

**Client**
- The escape banner: the message, the seconds left, Run (F) and Keep
  fighting.
- The Gather button.
- The sky layer on the map.
- The third equipment selector.

## Consequences

- Any future boss can offer an escape, and any element can be strengthened
  by gear, with data only.
- The wiki lists accessories and element boosts with the rest.
