# 0075 — Monsters with moves of their own; most consumables come from them

- **Status:** accepted
- **Date:** 2026-12-11

## Context

Most monsters only attacked, with a poison or a stronger blow now and then:
every fight felt the same until the boss. The apothecary sold every
consumable, so none of them was ever a find.

## Decision

- Every common monster has 2 to 4 moves of its own theme besides its
  attack (blinding, slowing, bleeding, armor-cracking, sweeping, a regen
  when hurt, taking wing for 15 s, going after the most hurt hero). The
  special ones come in cycles or once when hurt; the attack stays the most
  common. Elites and Minibosses have a sweep and a trick of their own
  (calling their kind, a storm, a constriction).
- The strong foes' damage was tuned again so each still wins as often as
  before (the sweeps made them deadly); the Mossback Troll lost some HP for
  its regen.
- The apothecary sells only Light Health Potion, Light Mana Potion,
  Antidote and Revival Stone. Every other consumable is loot, Common or
  Rare: each monster tends to drop the cure of what it causes, and Elites
  and Minibosses drop the rare ones often.
- Health Potion heals 400–560 (was 500–700), Strong Health Potion
  1200–1600 (was 1500–2000).

## Consequences

- Common fights take about as long as before; the campaign bot, buying
  only light potions, loses a few more fights (14 in 8 runs, 3 before) and still
  finishes chapter 1 every time.
