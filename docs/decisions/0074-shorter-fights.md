# 0074 — Shorter fights: less monster HP, harder hits from the strong ones

- **Status:** accepted
- **Date:** 2026-12-11

## Context

With the defense rework (0049–0051) and the skills' new Power (0073),
fights lasted too long: 20–35 s of game time for a common group, and 2 to
6 minutes for an Elite, a Miniboss or a Boss.

## Decision

- Common monsters have 20% less HP; Elites, Minibosses and Bosses 25% less
  (the Injured Lich's starting HP too).
- The strong ones hit harder (their natural Attack or Magic Attack, ×1.2 to
  ×3.2) until the simulator gives back the win rate each had: a shorter
  fight, not an easier one.
- Common monsters keep their damage: their fights are shorter and a little
  safer. The campaign bot finishes chapter 1 in 653 battles (788 before)
  with 3 defeats (22 before).

## Consequences

- Common fights take about 15–30 s of game time; strong foes about 50 s to
  4 min.
- If common fights become too easy, raise their damage, not their HP.
