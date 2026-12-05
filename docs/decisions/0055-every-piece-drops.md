# 0055 — Every piece of equipment drops

- **Status:** accepted
- **Date:** 2026-12-05
- **Revises:** 0050 (shop pieces only sold)

## Context

0050 had each band's shop piece only sold, and the heroes' starting gear,
a chest's bow and Rain's storm cape came from nowhere else: 46 of the 272
pieces could not be hunted. The author wants every piece to drop from some
monster; only quest items may come from chests alone.

## Decision

- The 46 pieces now drop from monsters of their band where the party meets
  them (band 1 up to the sewers and the Undercroft, band 15 on the Plains and
  in the Ravines), by theme: the goblin archer the light crossbow, the
  shaman the linen robe, the skeleton the round shield.
- Commons at 3%, as the band's other commons. The two rares: the Skylark
  Bow at 0.4% (goblin archer), the Storm Cape at 0.3% (gale wisp).
- `content-check` refuses a piece no monster drops.

## Consequences

- Shops still sell their band's shop piece; a lucky player may find it
  first.
- More drop rolls move every later random draw, so the bot's runs change.
  On seed 2, the party reached Grosk's camp with few potions and lost there
  10 times out of the 12 the bot allows. The bot used to give up training
  when the nearest trail sent it back (the camp's own path). Now it tries the
  next trail. Every seed from 1 to 8 finishes, but Grosk is the first wall
  of the arc to watch.
