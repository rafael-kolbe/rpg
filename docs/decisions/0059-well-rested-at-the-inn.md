# 0059 — A night at the inn leaves the party Well Rested

- **Status:** accepted
- **Date:** 2026-12-06

## Context

The inn and the temple did the same thing (heal HP and MP), and the temple
was free. Nothing made sleeping at an inn worth its price.

## Decision

A night at the inn costs **300 Kalds per party member**. It heals HP and MP
and leaves every hero **Well Rested**: a status that works as a Barrier, a
Magic Barrier and a Haste together, for **300 seconds of battle**. Its time
runs only in battle; what is left goes from one battle to the next
(`HeroState.well_rested`, the engine's `CombatantSetup.well_rested`). The
temple keeps healing for free and stays the return point. Both places say
in their texts what they do.

## Consequences

- A strong buff on purpose: it is bought in town, so it balances itself.
- The engine reports what is left of it at the end of each battle
  (`world::HeroAfter`), and the world keeps it in the save.
