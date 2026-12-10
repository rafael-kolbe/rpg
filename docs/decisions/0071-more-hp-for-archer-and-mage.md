# 0071 — More HP for the Archer and the Mage

- **Status:** accepted
- **Date:** 2026-12-10

## Context

With the Defense curve (0066) a tank takes less off every blow on top of
its larger HP, and a frail class takes more off a smaller one. Measured in
the `sandbox/ch1-*` parties (effective HP = HP ÷ (1 − Defense cut)), the
Archer had ~46% of the Warrior's HP but ~35% of its effective HP against
blows; the Mage ~39% and ~23%.

## Decision

- The level part of the HP curve rises for the Archer (base 148 → 200,
  9.44 → 12.0 a level) and the Mage (100 → 160, 9.1 → 12.0). The Vitality
  multiplier stays, so a full-Vitality build at level 99 stays below the
  Warrior (Archer 13,594, Mage 12,228, Warrior 14,121).
- The Injured Lich's Dark Bolt and Shadow Wave go to 26 and 13, and a few
  Elites and the Gutter Leviathan get a little more HP and Atk, so their
  fights keep their targets.

## Consequences

- Effective HP against blows: Archer ~40–47% of the Warrior (was 35–40%),
  Mage ~28% (was 23%); against spells the Mage holds ~71% (was 58%).
- Over 40 seeds, Lyra falls 37 times to the Lich (was 47), 13 in the
  Undercroft (was 22), 6 to the Hobgoblin (was 9).
- Campaign bot, 8 seeds: 801 battles, 31 defeats (was 895 and 38).
