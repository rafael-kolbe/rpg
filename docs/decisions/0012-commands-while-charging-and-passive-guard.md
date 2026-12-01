# 0012 — Commands while the gauge charges; Guard becomes passive

- **Status:** accepted; the fixed places in the spell grids are dropped by 0036
- **Date:** 2026-11-22

## Context

A hero's command could only be given once its ATB gauge was full, and three
time modes (Active, Wait, Turn) decided whether the world stopped while the
player chose. Wait stopped time only while a submenu was open, so it felt
like Active with a pause button; Turn froze everything at every full gauge.
Defend was a command that spent a whole turn to halve damage, which hardly
ever paid off, so it lived off the menu on the ← key. The party's bars sat in
a bottom panel, far from the avatars the target lines joined.

## Decision

- **A command is given any time while the hero's gauge charges** and runs
  when it fills. An item is reserved when chosen. A hero with no command when
  its gauge fills attacks a random enemy.
- **Withdrawing** (key C, pressed once to pick the hero and again to confirm)
  takes a command back before the gauge fills; the gauge **starts over at
  0**, so changing one's mind costs time. A new command needs the old one
  withdrawn first. Withdrawals are recorded with commands, so a resumed battle
  replays them; a saved battle recorded in the old format restarts instead of
  making the save unreadable.
- **Two time modes:** Active (time never stops) and Wait (everything stops
  while any hero the player commands has no command). Turn is gone: Wait now
  does what it did, without stopping on every full gauge.
- **Openings:** every gauge starts at 0–90%; enemies choose before the first
  tick, so their intents show before the heroes choose. In an ambush the
  ambushers start at 60–90% (not full); after a party ambush time stays
  stopped, in any mode, until every hero has a command.
- **Defend is no longer a command.** It becomes **Guard**: a physical hit has
  a 15% chance (+1 per 10 Luck) to be halved. Heroes will earn it as a
  passive in the Mastery tree (none has it yet); monsters get it from a timed
  technique (Guard Stance, 120 s).
- **Battle screen:** HP, MP and ATB under every avatar; the chosen command
  shows like an enemy intent, with a blue line (red for enemies), chevrons
  along the line, and a curve when two combatants aim at each other. The
  bottom panel is an Action window (the choosing hero's name and the
  commands) beside a Description window (what the entry does, its MP cost or
  how many are left). Spells and technics sit on a 3-column grid at **fixed
  places** for every hero (`content/menus.json`: offensive, support,
  ailments), unknown ones left as gaps, like FF7.
- **Sandbox:** campaign battles open on a setup screen (heroes and levels,
  monsters, bag, opening); Wait is the default.

## Consequences

- The engine no longer has an "awaiting command" state: a hero is charging
  (with or without a command), queued or out. The server stops time from
  `awaiting_command` (Wait) and `holds_for_ambush`.
- Every action needs a description in every locale, and every spell or
  technic a class learns needs a place in `content/menus.json`;
  `content-check` enforces both.
- Opening gauges up to 90% make the first turns harder: the level 1 fight
  against three goblins is won about 28% of the time in `make sim` (42%
  before). That fight is to be balanced on its own.
- The Mastery tree and Mastery experience are needed next, to hand out Guard and
  future passives.
