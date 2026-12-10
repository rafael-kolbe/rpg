# 0070 — Native Precision and Evasion, Blind takes a quarter

- **Status:** accepted
- **Date:** 2026-12-10

## Context

Precision and Evasion (0067) came only from attributes and gear: a goblin
had ~13 of each, a level 27 monster ~50. A cut by percent then weighed
nothing at low levels and more and more later: Blind (half the Precision)
took ~3% of hit chance from a goblin and ~10% from a level 27 monster.

## Decision

- Every hero and monster has **100 Precision and 100 Evasion of its own**
  (`NATIVE_PRECISION`, `NATIVE_EVASION` in `crates/engine/src/stats.rs`), added before
  everything else. The native Precision goes through the weapon kind's base
  hit like the rest, so an axe (85%) falls further behind and a dagger
  (110%) further ahead: a small, expected balance change.
- **Blind takes 25% of the Precision** (was half).

## Consequences

- Without statuses, the hit chance only moves by the weapon's share of the
  native 100 (axe −15 points, about −6% hit; dagger +10, about +1%).
- Blind now costs about 10–15% of hit chance at any level.
- Status screens and the wiki show numbers ~100 higher.
