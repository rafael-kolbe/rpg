# 0039 — A tier 2 element beats what its tier 1 relative beats

- **Status:** accepted
- **Date:** 2026-11-30

## Context

Lava, Ice, Lightning and Shadow had no relation with the tier 1 cycle: against
it they only struck a tier above (120 / 120 / 110 / 110%). The author wanted
each to keep the edge of its tier 1 relative.

## Decision

- Lava beats Wind (like Fire), Lightning beats Earth (like Wind), Shadow beats
  Water (like Earth), Ice beats Fire (like Water): the "beats" row, 200 / 200 /
  175 / 150%. `Element::overwhelms` in `crates/engine/src/element.rs`.
- Only one way: the tier 1 element is **not** immune back (as Fire is to a
  Water blow). Wind against Lava still strikes a tier below (90 / 80 / 70 /
  60%); the author asked for the first direction only.

## Consequences

- The wiki's chart and the "beats" of each element follow from the engine.
