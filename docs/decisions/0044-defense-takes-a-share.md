# 0044 — Defense takes a share that grows less with each point

- **Status:** accepted; what Defense is made of revised by 0049
- **Date:** 2026-12-01

## Context

Damage kept FF7's `(512 − Defense) / 512`. Defense in the game runs from 4
(a cave bat) to ~70 (Aldren in metal armor), so it took off 1% to 14%: armor
barely mattered, and a tank took nearly what a mage took. The author asked
for Defense and Magic Defense to count.

## Decision

- A blow loses `Defense / (Defense + 100)` (`soften` in
  `crates/engine/src/damage.rs`): 10 takes 9%, 30 takes 23%, 50 takes 33%,
  70 takes 41%, 300 takes 75%, never all of it. The same for spells with
  Magic Defense, and for a Burn's pulse.
- Each point is worth a little less than the one before, so stacking armor
  helps without ever making anyone immune; a mace or a crossbow ignoring part
  of it gains less against heavy armor than before.
- Monster HP took the difference, monster by monster, so each falls in as
  many blows as before (×0.95 for a goblin, Defense 6; ×0.74 for the Stone
  Gargoyle, Defense 49).

## Consequences

- Heroes in heavy armor take ~40% less than before; light armor almost the
  same. The bot's campaign: 5 defeats in 8 runs (8 before), ~45 min of
  battle each.
