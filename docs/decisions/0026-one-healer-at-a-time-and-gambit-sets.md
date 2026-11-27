# 0026 — One healer at a time; gambit sets

- **Status:** accepted
- **Date:** 2026-11-27

## Context

The author wants gambits picked by fight ("Farm", "Common monsters",
"Bosses", "Survival"…), not one list for every battle.

Measuring the Water Elemental showed that healing earlier made things worse.
Every hero follows its own list and the heal lines come first, so with
everyone hurt all three spent their turns drinking potions. A player would let
one hero heal while the others fight.

The old rule only kept two heroes from healing the same ally, compared effects
exactly (a cure spell and a potion did not see each other), and two heroes
planning the same heal could both give way.

## Decision

- **One healer at a time.** A gambit that restores HP (`Effect::Heal`,
  `Effect::RestoreHp`) is skipped while an ally already restores HP. That
  means a healing action in the queue, or the plan of an ally who acts first
  (a fuller gauge; the lower id on a tie, so two heroes never both give way).
  Revival keeps its own rule: no two revivals of one ally.
- **Gambit sets** (`crates/sim/src/gambit_sets.rs`): Common (the class's),
  Boss and Survival.
  - Both special sets heal early: Hi-Potion below 60% HP, Potion below 70%,
    Ether below 40% MP.
  - **Boss** (a race) gives the heroes **roles**, as the author suggested:
    - the toughest hero (most max HP) heals;
    - the others drop their HP healing lines (a revival stays) and fight.
  - **Survival** (a siege) lets every hero heal early, one at a time.
  - The bot picks:
    - Survival against several foes 10 or more levels above the party (the
      Lich and its zombies);
    - Boss against a leader, or a foe 5 or more levels above (the Water
      Elemental);
    - Common otherwise.
  - `sim --gambits` runs a scenario with one set.

## Consequences

- The bot lost fewer battles over the 8 seeds of the arc: 20 defeats, down
  from 28.
- Against the Water Elemental, roles with one healer beat two healers taking
  turns and everyone healing. A tired party reached the escape in 36% (level
  16) and 65% (level 18) of fights, against 35% and 57% with the class
  gambits. Roles cost the Lich fight, though, where only outlasting works:
  hence the two special sets.
- When the player can edit gambits, the sets become saved lists in the save.
