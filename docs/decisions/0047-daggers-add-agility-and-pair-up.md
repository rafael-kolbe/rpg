# 0047 — Daggers add Agility and can be wielded in pairs

- **Status:** accepted
- **Date:** 2026-12-02

## Context

Daggers hit lightly (×0.65 Attack, ADR 0043) and only had their critical
chance. The author wanted them to stand for speed, and to be wielded two at
a time, at a cost a future Assassin's passive will soften.

## Decision

- Equipment may add **Agility** to its wearer (`EquipmentDef::agility`,
  added in `World::hero_stats`): daggers give 2, 3, 5, 7, 9 and 12 by their
  level (1, 3, 6, 10, 15, 21).
- A dagger may go in the **left hand** while another is in the right
  (`Game::equip` in `crates/world/src/game.rs`). The second weapon adds half
  its Attack and does not change the kind, accuracy or element in hand
  (`progression::equipment_of`); both daggers' Agility counts. Putting
  anything but a dagger in the right hand, or emptying it, sends the left
  one back to the bag.
- The Warrior pays the half. The Assassin, when it comes, gets a passive to
  lessen it.

## Consequences

- The equip screen offers daggers for the left hand when the right holds
  one; its stat comparison shows a dagger's full Attack there, not the half.
