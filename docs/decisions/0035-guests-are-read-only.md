# 0035 — Guests are read-only, with skills fixed when they join

- **Status:** accepted; what a guest fights with revised by 0051
- **Date:** 2026-11-28

## Context

Guests (Corporal Merrick, Tobin) fight beside the party for a while. Their
skills came from their class (`ClassDef::actions`: the Guard's Cover).
Nothing stopped the player from:
- changing their gear (which would leave with them);
- spending Mastery points on them (their classes have no tree).

The author settled what a guest is: a Mastery Tree of its own with only the
skills it brings, all at level 1. It gains no Mastery experience, raises
nothing, and is read-only. If it joins again later, its skills may differ.

## Decision

- **Skills of a stay:**
  - `StoryEffect::Join` may name a guest's skills for that stay (`skills`).
    When it does not, the hero's own `HeroDef::guest_skills` hold.
  - They are kept on the hero for the stay (`HeroState::guest_skills`) and
    fought with at level 1, beside Identify; a guest uses no Mastery Tree.
- **The class field `actions` is gone:** only the Guard used it. Merrick
  brings Cover through `guestSkills`.
- **The server refuses** to equip a guest or raise its skills
  (`GameError::Guest`). A guest already gained no experience.
- **The menu shows a guest in every hero screen, read-only:**
  - Skills lists its skills at level 1;
  - Equip shows its slots without choices.

  Potions from the shared bag can still be used on it.

## Consequences

- A later scene can bring Merrick back with other skills without new
  content types.
- A guest's own bag (`guest_items`) stays hidden, as before; the game uses it
  in battle.
