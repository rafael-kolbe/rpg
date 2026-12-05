# 0043 — Each kind of weapon has an Attack of its own and a signature

- **Status:** accepted; the Attack multiplier per kind revised by 0050 (each piece has its own Atk)
- **Date:** 2026-12-01

## Context

Weapons of every kind followed nearly the same Attack by level; what set
them apart was the size table (from Ragnarok Online, kept on purpose), an
accuracy of 85 or 90% on axes and crossbows, a dagger's +5% critical chance
and a staff's Magic Defense. A sword and a mace differed only in size
multipliers. With the weapon weighing six times in the Attack (ADR 0042),
the author asked for stronger weapons and a clearer identity per kind.

## Decision

- **Attack by kind:** a sword's Attack by level is ~25% higher than before
  (level 1: 8, 3: 13, 6: 19, 10: 28, 15: 38, 20: 48, 21: 50); every other
  kind is a share of it: dagger ×0.65, greatsword ×1.4, spear ×1.25, axe
  ×1.7, mace ×1.15, bow ×1.05, crossbow ×1.3, blowpipe ×0.55, staff ×0.5.
  Accuracy by kind: 100% for dagger, sword, spear, bow and blowpipe, 90% for
  greatsword and crossbow, 85% for axe, 95% (the default) for the mace.
- **A signature per kind** (`WeaponKind::signature` in
  `crates/engine/src/size.rs`, added to the wearer's gear by
  `progression::equipment_of`): dagger +15% critical chance; sword and bow
  +5%; spear +10%; axe +50% critical damage; mace ignores 30% of the
  Defense, crossbow 15%; blowpipe +15 points on the chance of the statuses
  its user causes. Two new gear fields carry the last two
  (`Equipment::ignore_defense`, `Equipment::status_chance`).

## Consequences

- Each kind leads somewhere: the mace and the crossbow against armored,
  medium foes; the axe and the greatsword against large ones; the bow
  against small ones; daggers and blowpipes deal little and win on
  criticals and statuses.
- The bot's campaign: 1 defeat in 8 runs, ~28 min of battle each.

## Revision: a heavier axe

At ×1.45 the axe only tied the greatsword against large foes, its own
ground, while hitting less often and doing worse against small ones. It is
now ×1.7: expected damage a blow (Attack × hit chance) against large foes
1.50 against the greatsword's 1.26, against medium ones 1.13 against 0.95,
and still below it against small ones (0.75 against 0.95).
