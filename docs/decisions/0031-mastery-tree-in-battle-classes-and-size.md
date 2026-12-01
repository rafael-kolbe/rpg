# 0031 — The Mastery Tree in battle, class curves, new statuses and size

- **Status:** accepted
- **Date:** 2026-11-28

## Context

The Mastery Tree (0028) was designed and drawn in the wiki, but battles
still used the old way of learning by level. The four chapter 1 classes are
now designed (Warrior, Archer, Paladin, Mage). Their trees need:
- 27 statuses;
- passives;
- weapon kinds with a size table;
- class attribute curves with points to place (0030).

The author asked for all of it at once, tested with the campaign bot and
with sandbox battles against strengthened monsters.

## Decision

- **A hero's own actions.** A battle combatant carries its own version of
  each skill (`CombatantSetup.skills`, read through `Battle::def_of`): the
  content action is level 1, and each level's chosen option is applied on
  top (`world::mastery::skill_action`). Two heroes with the same skill can
  hit differently. The client's catalog shows each hero's own version.
- **Passives:**
  - Some become stat bonuses (max HP/MP, weapon damage and accuracy).
  - The others become engine passives (`status::Passive`, data-carrying),
    read where they act.
  - A skill shows only when the gear fits it: a weapon kind, a shield, or an
    elemental weapon.
- **Statuses.**
  - Placement goes through one path (`conditions::Placement`) that carries:
    - potency;
    - who placed it;
    - the weapon element.
  - Break stacks.
  - Sturdy bosses shrug a status off for 30 s after it ends.
  - Disease lets immune statuses through for a share of their time.
  - Burn, Bleeding and the MP drains pulse on their own timers.
  - Secondary blows set off nothing more: a reflection, a counterattack, the
    electrified arc and a Shadow Bind share.
- **Size × weapon kind** (`size.rs`): the pre-renewal Ragnarok table, copied
  on purpose with the author's approval, plus our crossbow and blowpipe.
  Monsters declare a size; characters are medium.
- **Classes:**
  - an automatic attribute curve to level 99;
  - `15 × band + 8` points per level;
  - a rising raise cost of `1 + v/10`;
  - story heroes place theirs by the class's story distribution.
  - HP grows as `x^1.5`. MP grows evenly, because skills cost their full
    price from level 1.
- **In the campaign:**
  - Victories give Mastery EXP.
  - The Mastery window spends points (`RaiseSkill`).
  - The Valcrest shops that were closed are now trainers. They reset a
    tree for 500 kalds (`ResetMastery`). Skills need no lesson (0032).
- **Sandbox:**
  - Campaign scenarios can give each hero:
    - a Mastery build;
    - gear;
    - gambits.
  - They can also strengthen the monsters (`enemyPercent`,
    `enemyHpPercent`).
  - `sandbox/mastery-*.json` holds every skill of the four classes at
    level 70 against strengthened bosses, for `make sim`. The setup screen
    still builds plain heroes.

## Consequences

- **Chapter 1 shifted.** Level 1 skills hit softer than the cheap technics
  they replace, and they cost 10 MP or more. The bot went from 0–4 defeats
  per run to 35–63 before rebalancing. The changes:
  - the early bosses and the Plains and sewer packs lost HP (`PLAN.md`);
  - Grosk became medium;
  - MP grows evenly.

  After that, the bot finishes the arc on every seed tried, with 1–12
  defeats and about 55–85 minutes of battle (the old content took about
  43). The Water Elemental ambush is most of the defeats.
- **The bot plays the tree.** It:
  - spends points in its class's build order;
  - restocks ethers before the Plains;
  - goes to rest by a way that keeps off a waiting scene when one exists.
- **New weapons not sold yet:**
  - Light Crossbow;
  - Reed Blowpipe;
  - Woodcutter Axe;
  - Ember Blade.

  They exist so the crossbow, blowpipe, axe and elemental skills can be
  tested. Shops will sell them when the story reaches them.
