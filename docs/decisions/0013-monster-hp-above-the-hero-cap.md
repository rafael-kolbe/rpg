# 0013 — Monsters may pass the heroes' 9999 HP cap

- **Status:** accepted
- **Date:** 2026-11-22

## Context

Every combatant's max HP was capped at 9999 and stored as a `u16`. The
Injured Lich, a boss of the first chapter, needs 14000 max HP (starting at
2000), and later bosses will need more: with one hit capped at 9999 damage, a
9999 HP boss falls to a single strong hit.

## Decision

- **Heroes keep the 9999 cap; monsters (and the forms they turn into) may
  reach 999 999.** The setup checks the cap by side.
- HP, max HP and the HP amounts in battle events are `u32` everywhere: the
  engine, the protocol and the hero's saved HP. JSON saves of before read the
  same.
- The 9999 cap on one hit's damage stays.

## Consequences

- A boss's HP bar can show numbers past four digits.
- Heroes' growth still stops at 9999, as the classes' curves say.
