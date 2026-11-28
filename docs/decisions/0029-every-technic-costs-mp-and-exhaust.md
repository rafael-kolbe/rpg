# 0029 — Every technic costs MP; Exhaust blocks technics

- **Status:** accepted
- **Date:** 2026-11-28

## Context

Spells cost MP and Silence blocked them, but technics were mostly free:
monsters held 1 MP and used their technics without limit, and a hero's
technic was held back only by its own MP. Nothing could stop a technic user
the way Silence stops a caster. The author wants both families to be paid
for and each to have its blocker. This is ahead of the Mastery Tree (0028),
whose trees mix technics and spells.

## Decision

- **What costs MP:** every technic and spell, a hero's or a monster's.
  Only these are free:
  - the plain attack;
  - items used through the Item command;
  - passives;
  - Identify on one foe (every class has it);
  - fleeing (a monster technic or a story event).

  `content-check` rejects any other technic or spell at 0 MP.
- **Prices:** technics cost less than spells. A hero's technics went down to
  2–6 MP, and the base MP and MP growth of the classes that use them went up
  (Warrior 16 + 2.0/level, Archer 20 + 2.6, Paladin 22 + 2.2; also the
  guests' classes).
- **Monster MP:** it has no cap of its own (`u16`, against the heroes'
  999). A common monster holds about five uses of its skills. Bosses hold
  more:
  - Grosk 150;
  - the Injured Lich 340;
  - the Silver Harpy 500;
  - the Water Elemental 500.

  Out of MP, a monster attacks, as the AI already does when a rule cannot be
  paid.
- **Exhaust:** a new harmful status, the twin of Silence for technics. Its
  cure item is still to be made; Purify cures it for now.
- **Every monster has a skill** of its own, except the level 2 Goblin. Nine
  monsters that only attacked got one:
  - Lunge, Gnaw, Slime Spit;
  - Hard Shell (Barrier on itself);
  - Numbing Bite (Slow), Rotten Grasp (Poison);
  - Wing Flurry (2 random hits);
  - Screech (Exhaust on everyone);
  - Guard Stance for the Stonecrab.

## Consequences

- MP is now a resource in every fight. The Death element (it takes max MP)
  no longer fells a common monster in one blow, as monsters used to hold
  1 MP.
- Balance shifted. The campaign bot is run again with this change.
