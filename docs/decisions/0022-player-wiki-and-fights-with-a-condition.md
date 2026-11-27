# 0022 — The player's wiki; fights that wait for the story

- **Status:** accepted
- **Date:** 2026-11-26

## Context

- The wiki showed every monster and item: a spoiler
  for players. The author wants the whole wiki kept for the sandbox, and a
  player's wiki that opens up as the game goes on.
  - A monster's page opens whole after the first fight with it, even a lost
    one that ended in a Game Over.
  - Items and equipment open when held or seen in a shop; actions when the
    party knows them.
  - Battle rules show from the start.
- The Silver Harpy's nest was a closed node until the hunt. The author wants
  the place open, with the Harpy there only during the hunt.

## Decision

- `Progress::known` (`world::Known`: monsters, items, equipment, actions).
  - It lives in the shared progress, so every mode adds to it.
  - Loading the Game Over checkpoint keeps the current `known`.
- `Game` notes what the party holds, wears and knows, and what the open shop
  sells. It does this after every command and at the end of every battle.
  Monsters are noted when a battle against them is ordered.
- `Wiki::known_to(world, known)` filters the whole wiki.
  - Actions shown: the party's, plus those of the listed monsters and items.
  - "Used by" lists only known monsters.
  - `statuses` and `elements` (`StatusKind::ALL`, `Element::ALL`) are always
    whole.
- Routes: `GET /api/wiki` needs a login and serves `/wiki`. The whole wiki
  stays behind the sandbox: `GET /api/sandbox/wiki`, served at
  `/sandbox/wiki`.
- `NodeKind::Battle::when`: outside it, the node stays open with no fight
  (the map shows it like a beaten one), and Enter shows the place's
  thoughts.

## Consequences

- Monsters a boss summons are noted only once fought on their own.
- Accounts made before this know only what they hold now. Monsters show again
  after the next fight with them.
