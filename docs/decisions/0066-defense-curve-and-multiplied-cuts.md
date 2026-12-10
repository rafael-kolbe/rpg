# 0066 — Defense as points on a curve; damage cuts multiply

- **Status:** accepted
- **Date:** 2026-12-09

## Context

Defense was half the Vitality (Spirit) plus twice the armor, and it took
`Defense / (Defense + 100)` off a blow. Wards, an aura, an oath and an
Arcane Barrier then added their percents, up to 90%. Two things bothered
the author:

- stronger percent skills (0065 and this round) would add up to immunity
  under a flat sum;
- the class did not show in how much a point of Vitality or Spirit
  protects, and armor and attribute were mixed in one hard-to-read number.

## Decision

- **Defense points** = Vitality × the class's weight + Armor × 6; **Magic
  Defense points** = Spirit × weight + Resistance × 6. The weights live in
  `classes.json` (`defense`): Warrior 1.75/1.5, Archer 1.5/1.5, Paladin
  2.0/1.75, Mage 1.5/2.0; monsters 1.5/1.5 (`engine::DefenseWeights`).
  1.5 a point and Armor × 6 are three times the old points, which the
  new curve turns into about the same reduction at chapter 1's numbers.
- **The curve** (`damage::reduction_bp`): 0.25% a point to 100 (25%),
  0.18% to 200 (43%), 0.12% to 300 (55%), 0.07% beyond, capped at 90% at
  800 points.
- **Every other cut multiplies what is left**: each ward, the best aura,
  an oath, an Arcane Barrier, then Guard and Barrier (50% each). 800
  Defense and a Barrier leave 5%. No single source passes 90%; a blow that
  lands takes at least 1. The old 90% cap on the sum is gone.

## Consequences

- Chapter 1's fights keep their win rates; they last a few seconds longer.
- Stacking defensive skills still pays, with diminishing returns, and
  never reaches zero.
- Over-weights of 0.75 a point (first tried for the Warrior's Spirit and
  the Mage's Vitality) left those classes weaker than before against the
  matching damage; the weights start at 1.5 so no class loses ground.
