# 0045 — Party conversations play on arrival

- **Status:** accepted
- **Date:** 2026-12-02

## Context

A node's party conversations (`banter`, ADR 0018) played only when the
player looked around, so most went unseen. The author wants every one to
happen as the party passes, when its moment has come.

## Decision

- On arriving at a node (walking there, back on the map after a fight, after
  resting, a find or a scene, or when a game loads), the first conversation
  here not seen yet whose `when` holds plays on its own, once a save
  (`Game::arrive` in `crates/world/src/game.rs`). A scene the story queued
  or the node's arrival scene comes first; a fight met on the trail comes
  first too, and the conversation plays when the party is back on the map.
- Looking around shows only Tauryen's thoughts, still optional.
