# 0062 — Monsters drop a range of Kalds; their MP follows their HP

- **Status:** accepted
- **Date:** 2026-12-06

## Context

A monster dropped a fixed sum of Kalds, and its max MP stayed at 10–30
whatever its HP: a 2865 HP ram had 30 MP. Death damage takes a point of max
MP every 30–60 damage and knocks out at 0, so Death would kill such monsters
long before their HP ran out. Mana potions had not followed the growth of
the heroes' MP.

## Decision

- A monster's Kalds are a **range** drawn on each win, set by its level:
  about 3.3× to 6.3× the level (a level-23 Crag Ram: 76–145), ten times that
  for a boss.
- A monster's **max MP follows its HP**: 5% for brutes, 8% for hybrids
  (Grosk, the Silver Harpy, the slimes), 15% for casters (Goblin Shaman, Gale
  Wisp, Water Elementals, the Lich). The **MP cost** of each monster-only
  action rose by the same ratio as its users' MP (the median, when several
  share it), so the number of uses stays about the same. Actions shared with
  heroes (Fire, Cover) keep their cost.
- Mana potions: Light 35–50 MP (50 Kalds), Mana 80–120 (150), Strong
  200–280 (650); the Twin Tonic gives 50–75 MP.

## Consequences

- Death drains a monster's MP without killing it before its HP is gone.
- Shared monster actions (Crushing Blow) give the strongest of their users a
  few more uses than before.
