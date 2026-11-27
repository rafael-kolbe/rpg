# 0019 — Closed ways stay on the map; lost saves go back to town; guests carry their own bag

- **Status:** accepted
- **Date:** 2026-11-25

## Context

- Nodes with a story condition disappeared from the map until it held, and a
  closed trail could not even be tried, so the player never learned why a
  way was closed.
- Moving a node (the Guild's board into the Guild) left saves pointing at a
  place that no longer exists; the only answer was raising the epoch, which
  wipes every save.
- Guests (Merrick, Tobin, and soon the Ashby siblings) drank from the
  player's bag.
- The Silver Harpy needed mechanics the engine lacked.

## Decision

**Closed ways stay on the map.**
- Every node shows, even one the story keeps closed: its way in is drawn
  red and the node gets a red ring. Fog of war still applies.
- A trail is open when its own condition and both ends' conditions hold.
- Trying a closed trail always answers, in this order:
  1. the tool the party lacks (`tool-<id>.needed`);
  2. else the trail's `closedScene` (a dialogue) or `closedNotice`;
  3. else `notice-way-closed`.
- `GameError::TrailClosed` is gone.

**Lost saves go back to town.**
- A town instance names its `hub` (Brookhollow's square, Valcrest's Guild),
  and the save remembers the last one visited (`Save::last_town`).
- A save whose position or temple no longer exists is moved there (or to
  the start) when loaded.
- The epoch is raised only when the story itself no longer fits.

**Guests carry their own bag.**
- A guest's items (`HeroDef::guest_items`) are its own, refilled for every
  battle; it never draws on the player's bag.
- In the engine, a combatant's own items are `Some` for monsters and guests,
  and `None` for the party's own heroes, who share the bag.

**The Guild's board is part of the Guild.**
- `NodeKind::Board` is gone. An NPC node lists the missions posted there
  (`quests`).
- `GameCommand::Board` opens them (button "See the missions", key B).

**Engine pieces for bosses like the Silver Harpy.**
- Elements: Earth and Wind.
- Statuses:
  - **Paralyze:** empties the charging gauge, −25% gauge speed (adds up with
    Slow), and each action fails 70% − 0.2% per Vitality.
  - **Flight:** melee actions cannot reach the target.
- `ActionDef::melee`, `also` (a second effect on each target the first one
  did not miss) and `hits` with the `random_enemies` target.
- Gauge speed is a percentage.
- Script conditions:
  - `user_has_status`;
  - `used_fewer_than` (replaces `once`);
  - `lacks_status_for`, for a barrier renewed some turns after it fades.

## Consequences

- Content no longer hides story places, and needs a message only where the
  generic one is not enough.
- Content can move or drop nodes without wiping saves.
