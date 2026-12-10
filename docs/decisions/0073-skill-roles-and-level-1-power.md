# 0073 — Each damage skill has a role, and the role sets its level 1 Power

- **Status:** accepted
- **Date:** 2026-12-10

## Context

Many skills started at Power 0–2, barely above a basic attack, and several
single-target skills were the same blow with another number (Explosion,
Gale, Judgment, Light Lance, Piercing Arrow): taken only to reach the
skills behind them.

## Decision

- Every damage skill has a role: the tree's basic blow (10), one with a
  strong effect (5–8), a specialist with a rule of its own (8–14), several
  blows (4–7 each), heavy (18–25), the tree's last (25–45), darts (3–5).
- Skills that were plain gained a rule the engine already had: Precise Shot
  +15% critical, Piercing Arrow ignores 30% of Defense, Judgment +30% on a
  weakness, Light Lance pierces Guard and Barrier, Gale leaves the gauge at
  30%, Explosion also hits a foe beside.
- To keep the tuned fights, the Elites, Minibosses and Bosses got 8–25%
  more HP each (the Injured Lich's starting HP too), back to the win rates
  they had. Common monsters stay: the campaign bot needs fewer battles
  (767 instead of 801) and loses fewer (16 instead of 31).

## Consequences

- Hero damage is up across the trees; later content is tuned against it.
