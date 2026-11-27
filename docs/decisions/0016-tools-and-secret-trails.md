# 0016 — Tools open secret trails

- **Status:** accepted
- **Date:** 2026-11-22

## Context

The forest and the sewers were short, with few chests, and nothing rewarded
looking around. Some places should stay closed until the player finds or
buys the right tool, without a story flag for each.

## Decision

- A **tool** (`content/world/tools.json`: rope, lantern, crowbar) is carried
  for good once found in a chest or bought: one of each, never sold. It lives
  in the save of each mode, like items.
- A `when` condition can ask for tools (`"tools": ["rope"]`) besides flags:
  a trail locked that way shows closed on the map until the party has it.
- Shops may sell tools (`ShopGood::Tool`); the Valcrest market sells the
  lantern and the crowbar. The rope is only found in the forest.
- The Burrowood forest and both sewer levels gained nodes, chests and secret
  places behind those tools; the sewer's broken wall became a safe place (no
  monsters on its trail). Three new instances: the forest's Dark Den
  (lantern), the Grated Galleries behind the sewer's rusted grate (crowbar,
  after the Lich) and the Underground River joining them both ways. Existing
  node ids stayed, so saves need no new epoch.
- A trail closed by the story may carry a reminder (`closedNotice`): with
  its tools in hand, the party gets a notice instead of a plain refusal.

## Consequences

- Validation checks every tool a chest, a shop or a condition names, and its
  name and description in every locale.
- New secret places need only data: a node, a trail with `when.tools`.

## Update (2026-11-22)

- The Underground River opens only after the Lich **and** a future quest to
  investigate the Dark Den's secret passage (flag `den-passage-quest`, not
  set by any content yet). Since the sewer closes after the Lich, the river is
  the way into the Grated Galleries: both wait for that quest. The route will
  lead toward the castle and the Catacombs.
- A closed trail may play a scene instead of a notice (`closedScene`): Lyra
  keeps the party on the way to the army post before her report, and the
  city guards turn it away from the sewer until the hunt begins. A closed
  trail with a reminder is marked `reminder` in the view: the client lets
  the player try it (it used to skip every closed trail, so no reminder ever
  showed) and the node beyond it shows half-fogged.
