# 0046 — A call draws each creature from a list

- **Status:** accepted
- **Date:** 2026-12-02

## Context

A summon (`Effect::Summon`) called one form only: Grosk's Call
Reinforcements always brought a plain Goblin. The author wanted it to bring
Goblin Archers too.

## Decision

- `Effect::Summon` takes `forms`, a list: each creature it calls is drawn
  at random from it (`crates/engine/src/effects.rs`). Grosk's Call
  Reinforcements calls a Goblin or a Goblin Archer; Horde Roar still calls
  three Goblins.
- With it, the author's numbers for the Burrowood camp: Goblin 70 HP (28
  EXP), Goblin Archer 110 HP (38 EXP), Grosk 900 HP. Called creatures still
  give no EXP, Kalds or drops.
