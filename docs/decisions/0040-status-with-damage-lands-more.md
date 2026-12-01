# 0040 — A status that comes with damage lands more often

- **Status:** accepted
- **Date:** 2026-11-30

## Context

A skill's second effect (a status after its damage) is rolled only when the
target survives the blow. Against chapter 1 foes Thunderbolt killed its target
in 58% of its hits, so its 40% Electrified took hold in about 16% of the casts;
Shield Bash's 30% Stun, in about 23% of the blows that left the foe standing.
The author played many fights without seeing either status and asked for
better chances.

## Decision

Base chances of the hero skills whose status rides on damage go up (in
`content/actions.json` and the level 1 `percent` of `content/world/trees.json`):

| Skill | Before | Now |
| --- | --- | --- |
| Thunderbolt (Electrified) | 40% | 55% |
| Shield Bash (Stun) | 30% | 45% |
| Smashing Blow (Stun), Consecration (Silence), Torrent (Slow) | 40% | 55% |
| Eruption (Burn), Quake (Break), Shadow Grasp (Shadow Bind) | 50% | 60% |
| Thunderstorm (Electrified), Meteor Shower (Stun) | 15% | 20% |
| Volcano (Burn) | 20% | 25% |
| Abyss (Shadow Bind) | 30% | 35% |

The level 3 and 5 steps (+10%, +20%) stay; the sum never passes 100%.

## Consequences

- Freeze (Ice Shard 25%, Blizzard 10%) stays rare on purpose: it triples the
  damage taken.
- Pure status skills (darts, Sleep, Disarm) keep their chances: no blow
  swallows their roll.
