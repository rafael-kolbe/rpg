# 0036 — Spell and technic grids packed

- **Status:** accepted
- **Date:** 2026-11-29
- **Changes:** 0012 (fixed places in the grids)

## Context

0012 gave every spell and technic a fixed place in the battle grid for every
hero, leaving a gap for what the hero had not learned: the same spell is
always in the same spot. With the Mastery Trees a class has 28–36 skills; a
hero early on knows two or three of them, scattered across a grid of gaps.
The author asked for a more practical layout.

## Decision

- **No gaps:** the Magic and Technic grids list only what the hero has,
  packed, in the order of `content/menus.json`.
- Items were already packed.

## Consequences

- A spell's place now depends on what the hero knows; the order still keeps
  offensive, support and status skills together.
- Choosing the order in the settings is left for later (`PLAN.md`).
