# 0024 — Item rarity and drops

- **Status:** accepted; "once per account" for a Unique becomes once per account per mode in 0028
- **Date:** 2026-11-27

## Context

The author settled the rules:
- items have a rarity: Common, Rare, Epic, Legendary or Unique, which is their
  color;
- every drop a monster lists rolls on its own, so all may come at once;
- a drop may come in an amount;
- chances go down to 0.01%;
- a Unique piece drops once per account, and never while the account holds
  one, even one that came from a trade.

How often a drop comes (the wiki's frequency band) is not the item's rarity.

## Decision

- **Rarity:** `engine::Rarity` is a field of `ItemDef::rarity` and of
  `EquipmentDef::rarity`, Common by default. The battle ignores it.
- **Drop format** (`world::def::Drop` and `EquipmentDrop`):
  - `chance` is a `Chance` in basis points, read from text (`"0.05%"`);
  - `count` is `DropCount [min, max]`, `[1, 1]` by default.
- **Rolls:** `Rng::chance_basis_points` rolls each drop; the amount is drawn
  evenly between min and max.
- **Unique:** `Progress::uniques` records the Unique pieces dropped for the
  account. A Unique piece is skipped:
  - when it is already recorded;
  - when the party holds it (bag, inventory or worn);
  - when another one dropped in the same battle.
- **Validation:** a count of at least 1 with min ≤ max. A Unique piece drops
  alone, at 0.01%.
- **Wiki:** each monster's loot is one list with the amount, the chance, the
  frequency band, and the name in its rarity color.

## Consequences

- A Game Over restores the progress, so a Unique lost that way can drop
  again.
- When trading comes, it must keep "one per account" too.
- The Water Amulet and the storm cape are Rare; everything else stays Common.
