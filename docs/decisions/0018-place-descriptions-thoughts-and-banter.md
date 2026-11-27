# 0018 — Place descriptions, Tauryen's thoughts and party banter

- **Status:** accepted
- **Date:** 2026-11-22

## Context

The map panel only listed keys; a path node had nothing to say, and Enter
there did nothing. The world needed more life: what a place is, what
Tauryen makes of it, and optional moments between party members that build
their characters without moving the plot.

## Decision

- Every node has a description, `place-<instance>-<node>` (checked in every
  locale), shown in the panel under the map while the player stands there.
- Where a node has nothing else to do (a path, an opened chest, a won fight,
  an NPC with nothing to say), Enter/Z **looks around** instead of failing:
  1. the first `banter` talk (a plain dialogue) whose `when` holds and that
     this save has not seen yet plays, once (`Save::banter_seen`); talks
     are never announced on the map;
  2. otherwise Tauryen's next thought from the first `thoughts` set whose
     `when` holds (`thought-<instance>-<node>-<key>-<n>`), shown in italics;
     one look reads every line of the set in order in the same window, then
     closes (so the player knows when it is over).
- **L** (`GameCommand::Look`, the "Look around" button) looks around at any
  node, whatever else it offers: exits, shops, temples and sealed doors have
  thoughts too.
- `Condition` gained `party`: heroes who must be in the party, so a talk or
  a set of thoughts can depend on who walks along.
- The texts live in `locales/<locale>/places.ftl` (descriptions, thoughts)
  and `banter.ftl` (the talks' lines); the talks are dialogues in
  `dialogues.json`. They are drafts until the author approves them
  (`STORY.md`).

## Consequences

- A new node needs a description in every locale, or `content-check` fails.
- The bot settles thought scenes like any other notice.
