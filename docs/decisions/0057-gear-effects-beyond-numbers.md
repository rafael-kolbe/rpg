# 0057 — Gear effects beyond numbers, and potions at the heroes' scale

- **Status:** accepted
- **Date:** 2026-12-05

## Context

Most pieces only raised attributes: of 74 Rare and Epic pieces, 27 had no
effect at all. The author asked for more varied effects, taken as ideas
from another game's item database (procs on hit, statuses sent back,
drawbacks, extra loot, a full revival). The health potions also still healed
as before the HP rework (0049): a Light Health Potion gave a level 10
warrior less than 10% of its HP.

## Decision

- Three new passives in the engine: **Frailty** (damage taken from anyone
  is higher), **Misfortune** (after each of its own actions, a chance to fall
  into a status) and **Full Revival** (revived, back with full HP and MP).
- A piece's attributes may be **negative** (the price of a piece that gives
  much); the hero's total stays between 1 and 255.
- **Bounties** on a piece or set: each foe of a race beaten may leave an
  item besides its own drops. The gear of the whole party counts. Rolled in
  `world`, not the engine: drops are the world's.
- Buffs on hit and statuses sent back need no new code. `AutoCast` and
  `CastWhenHit` already put a friendly action on the wearer and a hostile one
  on the foe. Two status-only actions, Jolt (stun) and Rend (bleeding), exist
  for gear to set off. As technics they carry an MP cost, never paid when gear
  sets them off.
- Every Rare and Epic piece has at least one effect beyond numbers. Three
  new accessories carry a price: Lullaby Mask, Bloodoath Band and Sunrise
  Charm.
- Health potions heal about 2.5 times more: 200~300, 500~700, 1500~2000.
  Ten new consumables: a tonic of HP and MP, a party heal, cures by ailment,
  buffs, and the Dawnstone (revive at 60%, bosses only).
- An action's second effect shows what both effects have as `also<Name>` in
  its description (`alsoAmount`). An item's second effect also works outside
  battle.

## Consequences

- The bot's runs lose fewer battles (about 7 per run against 13 before, seeds
  1 to 8), mostly from the stronger potions. Every seed still finishes the
  arc.
- Potion prices rose less than the healing (30, 90, 600): potions are cheaper
  per HP than before. Watch the economy when playing.
