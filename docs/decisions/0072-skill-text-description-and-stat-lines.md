# 0072 — A skill's text: what it is, then its numbers in green

- **Status:** accepted
- **Date:** 2026-12-10

## Context

A skill's description mixed what it is with its numbers ("A shout: +20%
physical damage for 15 s"), and each screen filled the numbers its own way:
the skills screen with level 1's, the battle with the hero's own, the wiki
with level 1's again. The battle also listed what the traits changed
("+8 Power", "−3 MP") beside numbers that already held them.

## Decision

- `skill-<id>.description` says what the skill is in the game world, with
  no numbers. `skill-<id>.stats` lists its numbers and rules, one per line
  (`<what> <+/−><number><unit>`, or a rule such as "Needs an elemental
  weapon"); `action-<id>.stats` points to it. `StatLines` (in `web/src/ui/`)
  draws them in green under the description, everywhere.
- The numbers are those of the level reached: the battle's come from the
  server (the hero's own action); the skills screen builds them from the
  choices taken (`skillNumbersAt`, staged ones included), as the server does.
- Power and MP stay in the corner. The trait lines keep only what the
  numbers cannot show: extra targets, a technic's critical chance, a spell's
  echo chance.

## Consequences

- Every skill got a new description and stat lines in both languages.
- Items and monster actions keep their one-line descriptions with numbers.
