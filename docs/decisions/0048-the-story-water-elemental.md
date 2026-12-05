# 0048 — The story's Water Elemental is a monster of its own

- **Status:** accepted; its lower Magic revised by 0050 (the story Elemental is its own monster still, with full Magic)
- **Date:** 2026-12-02

## Context

Scene 17's Water Elemental (a level 33, Gold-rank foe met by a level ~16
party) hit too hard with the new damage formulas. The author wants that one
fight softer, without touching a common Water Elemental that may later spawn
somewhere, and without making it a boss.

## Decision

- Scene 17 fights `plains-water-elemental`, a monster apart in
  `content/world/monsters.json`, named and drawn as the common one
  (`monster-plains-water-elemental`, its own portrait file). Its Magic is 5
  instead of 42: a monster's spells strike with `1.5 × (Magic + Level)`, so
  it deals half (57 against 112 of Magic Attack). It keeps the offer to run
  (Rain's line); the scene gives the Water Amulet, so it does not drop one.
- The common `water-elemental` keeps its full strength and its 2% amulet,
  and no longer offers an escape, which belongs to the scene.
