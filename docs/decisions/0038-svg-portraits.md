# 0038 — SVG portraits for everyone, no turned-away look

- **Status:** accepted
- **Date:** 2026-11-29
- **Changes:** 0008 (placeholder avatars); the Distracted look in `PLAN.md`

## Context

Every combatant and speaker was a disc with the initials of its name. The
plan foresaw avatars built from pieces, each with a turned-away variant for
Distracted, which mirrored the whole disc meanwhile (and the initials with
it). AI-made art was considered; a sample of hand-written SVG portraits
read well enough at battle size and was approved.

## Decision

- **One SVG per name message id** in `web/src/avatars/art/`
  (`hero-lyra.svg`, `monster-goblin.svg`, `npc-delia.svg`): 64×64, no
  background, drawn to be clipped by a disc. Each is its own file, edited one
  by one.
- **`Portrait`** draws the disc (`--portrait-disc`: blue for the party and
  NPCs, red for foes) with the drawing, or the initials while none exists.
  Battle, menu cards, dialogue and the wiki use it.
- **A test** keeps a drawing for every hero, NPC, monster and sandbox name
  in the locales, and no drawing without a name.
- **Distracted has no look of its own:** the status icon (and, in an
  ambush, the battle's message) says it. No turned-away variants.

## Consequences

- A new monster, hero or speaker needs its SVG (the test fails without one).
- Appearances not yet in `STORY.md` (Tauryen, Lyra, the NPCs) are drawn as
  drafts; a sheet's appearance, once written, is what the drawing follows.
