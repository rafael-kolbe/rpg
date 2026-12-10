# 0068 — Monster categories, Elites and rare spawns

- **Status:** accepted
- **Date:** 2026-12-10

## Context

Every monster was a common or, with `sturdy: true`, a story boss. Maps had
nothing to hope for or fear besides their commons, and a creature called
into a battle was no different from one met there.

## Decision

- **A category per monster** (`engine::MonsterRank` in the battle setup,
  `rank` in the content; common is the default): Common, Elite, Miniboss,
  Boss. Miniboss and Boss are sturdy (the 30 s status immunity, half Mana
  Drain, the gear's "against bosses"); `sturdy` is gone. **Summon** is not a
  kind but a role: a combatant called in by Summon or Reanimate is marked
  `summoned`, and it never pays experience or loot (rewards come from the
  monsters the battle began with).
- **Elite:** one per map with encounters (`elite` in the instance; in the
  sewer, only on its second level). In every drawn fight of the map (trail,
  ambush, gathering spot) there is a 5% chance that one foe of the group is
  replaced by it: the group keeps its size and never holds two. Story
  fights never get one. The map may hold it back behind a story condition
  (`when`), honored only in Story Mode: the forest's two maps wait for
  Lyra's report in Valcrest.
- **Rare foes** (`rares` in the instance): a Miniboss at 2–3 spots (never a
  rest spot), 1% on each arrival, back 2–3 h after it falls; a respawning
  Boss would sit at one spot with 100%, back 6–8 h (none yet). It takes the
  place of one foe of a group drawn from the trail walked.
- **The respawn is global and the server's alone.** The table `rare_spawns`
  keeps when each fallen rare comes back, loaded at startup, so a restart
  changes nothing. The game (pure, no clock) only learns which rares are
  gone, and reports the ones it beat. The first victory draws the time and
  marks it gone at once; later victories while it is gone change nothing
  (in memory and by the upsert's `WHERE`), so holding a fight open cannot
  push the respawn later, and the client never sees a time.
- New creatures, not stronger copies of commons: seven Elites and two
  Minibosses, tuned by simulation against a party of the map's level (Elite
  beats it ~5–15% of the time; Miniboss ~25–40%).
- The Injured Lich's Dark Bolt and Shadow Wave gain power (24 and 12):
  its party now wins ~90% with ~32% HP left (was 100% and 52%).

## Consequences

- Hobgoblins stay commons in the data; the bosses are Grosk, the Injured
  Lich, the Silver Harpy and the story's Water Elemental
  (`plains-water-elemental`). The other Water Elemental is a common,
  with no spawn yet.
- The wiki shows a monster's category and, for a rare foe, its spots,
  chance and respawn range, never the time left.
- Two players beating the same rare together both get the rewards; the
  first time drawn stands.
