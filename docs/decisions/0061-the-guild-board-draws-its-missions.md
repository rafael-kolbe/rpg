# 0061 — The Guild's board draws its missions and their pay

- **Status:** accepted
- **Date:** 2026-12-06

## Context

The board listed a few fixed missions, each paid once with a small fixed sum
(120 to 600 Kalds). A mission item dropped only by chance, and the progress
was a counter that the item never backed.

## Decision

- The board shows **5 missions drawn** from those of the player's **rank**
  (~20 per rank, `board: true` in `quests.json`), drawn again after a
  promotion.
- Every board mission asks for **proofs of the hunt**: each monster drops
  one (100%), only while its mission is the one under way and proofs are
  still missing. **One board mission is under way at a time**; the player
  switches when they like. The proofs stay in the bag, so the progress is
  what the party carries.
- A mission is **handed in at the board**: its proofs are given up, the pay
  comes, and another mission is drawn into its place.
- The pay is **drawn when the mission is posted**, from its rank's table
  (`rewards.json`): Bronze 2000–3000 Kalds; Silver 4000–6000 Kalds and a
  piece from a list of 20 common and 5 rare band-15 pieces. The same mission
  pays differently each time it shows up.
- The story's missions stay apart: the story starts them, they complete by
  themselves, and they pay from the same table. The rats and the crocodiles
  ask for proofs at 100% too, in larger counts (16 and 13). The rats' scene
  with the squad plays at 6.
- The promotion hunt also pays a **Surprise Box** (`boxes.json`), opened
  from the items menu into an Epic band-15 piece drawn from its list.

## Consequences

- Missions are a steady source of money and, from Silver on, of gear.
- New saves draw the board the first time it is read. Old saves drop board
  missions from the story's counters; their progress is not carried over.
