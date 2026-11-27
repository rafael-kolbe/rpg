# 0025 — The Ghost element; the Water Elemental takes plain blows

- **Status:** accepted
- **Date:** 2026-11-27

## Context

Now that the game has elements, the author let the Water Elemental be a plain
Water 2 foe. It is no longer immune to plain attacks, and Rain's in-battle
warning is gone. Both mechanics stay for a future battle.

The author added a 15th element, Ghost, in tier 2:
- it beats itself (Ghost → Ghost), so Ghost on Ghost deals double instead of
  being absorbed;
- no Neutral attack hurts it.

## Decision

- **The element:** `Element::Ghost`, tier 2, with `beats() == Some(Ghost)`.
  `element::outcome` checks "beats" before "same element" and "immune", so
  Ghost on Ghost is ×2.
- **Neutral attacks:** `element::neutral_outcome(defense)` returns Immune
  against Ghost and the plain damage otherwise. The battle, the preview and
  the gambits use it for attacks with no element.
- **Wiki:** the damage table gains a Neutral row (Immune for ghosts).
- **Client:** Ghost has its own color and sound.
- **Water Elemental:** it drops `immuneTo` and `lines`, and the
  `battle-rain-mana-only` message goes with them. `CombatantSetup::immune_to`,
  `CombatantSetup::lines` and the line box stay; the engine tests still cover
  them.

## Consequences

- A Ghost foe needs elemental blows: plain attacks and non-elemental spells
  do nothing to it.
- The browser test of Rain's line is gone with its content.
