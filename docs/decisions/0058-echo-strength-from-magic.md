# 0058 — An echo's strength comes from Magic

- **Status:** accepted
- **Date:** 2026-12-06

## Context

An echo (a spell's critical) repeated the spell at 50% of its damage or
healing, plus 1% every 10 Strength, as a critical hit does. Mages and
healers seldom raise Strength, so their echoes stayed near 50%.

## Decision

An echo's strength grows with **Magic**: 50% plus 1% every 10 Magic (75% at
255). Its chance stays with Luck: half the critical chance. A critical hit's
strength still grows with Strength.

## Consequences

- The spellcaster's own attribute makes its echoes stronger; Strength no
  longer helps spells.
- Monsters' echoes follow their Magic too.
