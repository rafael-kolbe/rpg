# 0023 — The elemental table

- **Status:** superseded in part by 0027 (the multiplier)
- **Date:** 2026-11-26

## Context

Each monster used to list its weaknesses, resistances and immunities by
element (2×, 0.5×, 0). Gravity was a special element that dealt a share of
the target's current HP.

The author designed a real elemental table:
- three tiers of elements, relations between them, and levels 1–4 that scale
  the damage;
- a defense element on every combatant;
- effects of their own for the four tier 3 elements.

Percent-of-HP damage was dropped. Against a 9999-HP hero it kills a boss's
target outright, and against bosses it gives the player a sure 9999 that a
boss never gets back.

## Decision

**Elements** (`engine::element`)
- `Element` has 14 values in three tiers, with `tier`, `beats` (the tier 1
  cycle) and `pair` (Holy/Dark, Life/Death, Gravity/Plasma).
- `ElementLevel` goes from 1 to 4, with weights 1/3/6/10, and is checked when
  loaded.
- `Elemental` is the attack's element and level; `Attunement` is the defense
  (an element or Neutral, and a level).
- `element::outcome(attack, defense)` returns one of:
  - `Damage(Ratio)`: level × relation × tier, multiplied;
  - `Immune`: the defender's element beats the attack's;
  - `Absorbed(Ratio)`: the same element.

  It uses exact fractions, never floats.

**Combatants and actions**
- `CombatantSetup::affinities` is gone; `CombatantSetup::element` replaces it
  (Neutral 1 by default).
- Damage effects carry `Option<Elemental>`.
- `Effect::PercentCurrentHp` and the `gravity-crush` spell are gone: tier 3 is
  only for rare monsters and late bosses, named when they come.

**Tier 3 effects** (after a blow that dealt damage)
- **Life:** heals the striker 100% of the damage per level, past the 9999 cap.
- **Gravity:** takes Dexterity. It is counted in weighted units, so mixed
  levels add up exactly. At 0 Dexterity the target gets `StatusKind::Timeless`.
- **Death:** takes MP and max MP. At 0 max MP the target gets
  `StatusKind::Death` and falls; a revival misses.
- **Plasma:** draws statuses from a provisional list, as many as its level.
  The striker's Luck helps.

**Timeless and Death**
- Both outlive a knockout.
- Timeless freezes the gauge, holds the queued action, and refuses commands
  and withdrawals.
- A side whose standing members are all Timeless has lost.

**Max MP and display**
- Max MP must be at least 1 for every combatant (the spirit). Monsters at 0
  now have 1.
- `BattleEvent::Damaged::affinity` (Weak / Resist / Immune) is derived from
  the result and only drives what is shown.
- New events: `DexterityLost` and `MaxMpLost`.

**Content**
- Every monster got an element from what it is (slimes and crocodiles Water,
  trolls and rams Earth, birds Wind, undead Dark…).
- Every elemental action is level 1.
- `shadow-wave` became Shadow and `dark-bolt` Dark.

**Client**
- One color per element.
- "Immune" shows as a word with no 0. "Weak" and "Resist" follow the number.
- Restored HP and MP read "+N HP" and "+N MP". Absorption shows as healing.
- Statuses read "Resist Poison" and "Immune Poison".
- The wiki shows each monster's element and the whole table in its Battle
  tab.

## Consequences

- The Water Elemental (Water 2) is harder for the Ashby siblings:
  - Rain's Lightning 1 deals 1×.
  - Her Water spells heal it, and Fire does nothing.
  - The trio at level 16 no longer wins (17% before). Escaping still works,
    and the arc test passes.
- Not built yet (no content uses them):
  - a hero's element sources (gear, technics, spells, items; levels add up,
    capped at 4);
  - weapon elements on plain attacks and technics.

  `PLAN.md` holds the rules.
