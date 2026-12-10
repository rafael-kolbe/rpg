# 0064 — The world map as a grid of squares

- **Status:** accepted
- **Date:** 2026-12-07

## Context

The world map drew each region as a hand-written SVG outline (`shape`,
`label` in `regions.json`). With three regions stacked in a column it read
as three blobs, said nothing of the places inside them (the Plains west of
Valcrest, the Ravines west of Burrowood) and was hard to keep in step with
new instances. The author will draw a real map later; until then the map
needs to be plain and correct.

## Decision

- **One square per place above ground**, as in Ragnarok Online's world
  map. An instance gives its square as `cell: [column, row]`; dungeons
  have none. `content-check` fails when two instances share a square.
- The server sends `GameView.worldMap`: every square, with its place
  (instance, region, terrain, whether the player is there) only once
  explored; fog before.
- The client lays them out as a CSS grid, colored by terrain, the
  player's square outlined; the region's name goes under the place's when
  they differ.
- **Regions stay** as the parts of the world that group instances (and
  name them on the map); their outlines are gone.

## Consequences

- A new place above ground needs a free square next to its neighbors.
- Inside a dungeon no square is marked as the player's.
- Replacing the grid with an illustrated map later changes only the
  client and the `cell` data.
