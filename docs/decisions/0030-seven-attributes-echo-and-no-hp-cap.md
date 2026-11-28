# 0030 — Seven attributes, the echo, and no cap on HP and MP

- **Status:** accepted
- **Date:** 2026-11-28

## Context

Online characters will place their own attribute points (0028). Seen that
way, the six FF7-style attributes were uneven:
- **Dexterity** held ATB speed, accuracy and evasion. Speed is the strongest
  thing in an ATB fight, so every build would pour points into it.
- **Vitality and Spirit** gave one defense each and little else.
- **The Archer** hit with Strength, like a sword.
- **Spells** had no critical at all.
- **The caps** of 9999 HP and 999 MP left no room for a tank to outlast a
  devastating blow.

## Decision

**Seven attributes:**
- Agility is split off Dexterity. It takes ATB speed (0004's curve,
  unchanged) and evasion.
- Dexterity keeps accuracy and stealing. It also drives the attack of
  long-range blows (any physical action that is not melee: bows, crossbows,
  blowpipes, throws), as Strength does up close.
- Gravity now takes Agility.

**HP and MP:**
- Vitality raises max HP and Spirit raises max MP, by 1.5% every 4 points
  (+95% at 255), on top of the class curve. HP and MP are not points to
  place.
- Neither has a cap any more, for heroes or monsters. The 9999 cap holds
  per hit and per heal.
- Monsters are written with their final numbers; the rule builds heroes'.

**Items received:** potions restore 1% more every 5 Vitality of whoever
receives them, and ethers 1% more every 5 Spirit.

**Secondary attribute:** an action may name one attribute that adds 1% every
5 points to its damage, healing, status chance or status duration. Any
attribute may serve. Shield Bash gets Vitality on damage, and Poison Arrow
gets Luck on chance. The wiki shows it.

**The echo:** this is a spell's critical.
- Its chance is half the critical chance.
- The spell comes again for free, at 50% of its damage or healing, plus 1%
  every 10 Strength (75% at 255).
- It lands on as many targets as the spell reached, drawn at random from
  the side it was aimed at. It repeats a target only if the spell may.
- An echo never echoes.
- Only damage, healing and statuses echo; revivals, summons and Devour do
  not.
- On average a spell gains about as much from the echo as a blow gains from
  its critical.

**Physical critical:** 130%, plus 1% every 10 Strength (155% at 255). So
Luck decides how often a critical or echo comes, and Strength how strong it
is.

**On screen:**
- Several numbers on one target from one action come one after the other,
  250 ms apart.
- An echo shows "Echo!" over the caster.

## Consequences

- **Content:**
  - every combatant got Agility, its old Dexterity, so speeds did not move;
  - monsters with long-range blows (Goblin Archer, Steppe Hawk, Gale Wisp,
    Silver Harpy) took their old Strength as Dexterity, so their damage
    did not move;
  - the Archer's old Strength became its Dexterity;
  - class HP and MP were scaled down so a level-15 hero stands where it
    did before Vitality and Spirit raised them.
- **The bot** still clears the arc on all 8 seeds: 8 defeats in 341 min of
  battle (the MP change alone gave 6 in 345).
- **Still to do:** the class curves are redone class by class with the
  Mastery Tree. The Online characters' point costs are still to set.
