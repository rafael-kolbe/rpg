# 0037 — Skill icons from Game Icons

- **Status:** accepted
- **Date:** 2026-11-29

## Context

The Mastery Tree screen draws every skill as an icon. A handful of
hand-drawn shapes (one per role) left 120 skills looking alike; the author
asked for one icon per skill that matches its name, on the color of its
element.

## Decision

- **Drawings:** Game Icons (game-icons.net, CC BY 3.0), through the
  `react-icons` package (MIT, `react-icons/gi`). Each skill id maps to its own
  drawing in `web/src/game/menu/skill-icons.ts`; a unit test keeps every
  skill of `content/world/trees.json` there, each with a different one.
- **Color:** the background is the color of the skill's action element
  (neutral without one); a passive is white and round; a skill not learned
  is dark, grey and padlocked.
- **Credit:** CC BY asks for attribution: Config → Credits names the
  authors and links game-icons.net and the license (`CreditsScreen.tsx`).

## Consequences

- A new skill needs an entry in `skill-icons.ts` (the test fails without
  one). The map lives in the client, like the element colors: it is how a
  skill looks, not a rule.
- Only the icons imported are bundled.
