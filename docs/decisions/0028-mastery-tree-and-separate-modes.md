# 0028 — The Mastery Tree as a class skill tree; modes kept apart

- **Status:** accepted; implemented by 0031; the trainer selling level 1 is superseded by 0032
- **Date:** 2026-11-27

## Context

The plan had a Mastery Tree modeled on a licence grid: neighboring squares
unlocked with points, a square only granting the *permission* to use a spell
or a piece of equipment, which still had to be bought or found. Heroes would
each have a tree of their own, recruits one large shared tree. The total was
80 points (75 Mastery levels plus 5 bonus points). Classes also learned their
technics and spells by base level (`learns`), and the two modes shared items
(story items worked in Online too).

The author dropped that model. Unlocking equipment in a tree is a chore, the
permission/obtain split adds a second gate on top of the points, and a grid
does not make class identity visible. The modes sharing items and characters
also made balancing one of them always depend on the other.

## Decision

**Classes and the tree:**
- There are 9 classes, the same in both modes, and every class has a story
  hero. No class change or promotion: one class from level 1 / Mastery 0 to
  99 / 75. Equipment is restricted by class (weapon and armor kinds), never by
  the tree.
- Each class has one tree, top-down with prerequisites, like the
  pre-renewal Ragnarok skill tree in shape (names and numbers are our own).
  The story hero and every Online character of that class share it.
- Nobody learns skills by base level any more. Only the plain attack and
  Identify (unlocked for every class, level 1 only, no cost) sit outside it.

**Points and costs:**
- 1 point per Mastery level, plus 1 bonus point every 5 levels: 75 + 15 = 90.
- Active skills have 5 levels costing 1/1/2/2/3, so 9 points take one to the
  top. The levels follow one pattern:
  1. unlock;
  2. +damage or +effect;
  3. +1 target (with +MP) or −MP;
  4. +damage or +effect;
  5. +1 target (with +MP), −MP or ++damage.

  The player picks among the options a skill offers, and the pick holds until
  a reset.
- **Damage** adds to the skill's base power: +50% for a skill without an
  element, +20% for one with an element; ++damage is twice that. This is
  because the elemental multiplier already rewards an elemental skill. At base
  100, a maxed plain skill reaches 300 and an elemental one 180, which is 360%
  against a weakness.
- **MP** changes are whole numbers per skill. Every hero skill starts on one
  target; how extra targets are chosen is the skill's own (picked, neighbors,
  random, repeats allowed).
- Passives have 5 levels at 1 point each, with a small +effect only, and serve
  as prerequisites. Five points of a passive must be worth clearly less than
  the nine of an active.

**What a class's tree can cost:**
- Prerequisites form a web: a skill may need several others at level 1, 2
  or 3.
- The "paths" are a class's main skills. The number of skills and paths
  varies by class.
- `content-check` will hold every class to two budget rules:
  - maxing all main skills does not fit in 90 points;
  - with up to 3 paths, unlocking every skill at the minimum the
    prerequisites ask fits in 90.

**Learning and resets:**
- A class trainer in a town sells level 1 of each skill, once and for good: a
  reset does not take it back. Towns and prices keep the strongest skills for
  later in the story and drain money.
- Each story hero has 2–3 story-only skills, freed by a story event. They are
  free and level 1 only.
- A level once taken stays until a reset. There are three resets (skills,
  attributes, both), each at a fixed price that does not grow; a special item
  makes one free.
- Monster skills follow no pattern and have no level.

**Classes, slots and MP (settled the next day, 2026-11-28):**
- A tree mixes technics and spells.
- Every technic and spell costs MP, for heroes and monsters alike; only the
  plain attack, items and passives are free.
  - Monster MP is tuned for this and has no cap (999 is the heroes' cap).
  - Silence blocks spells, and a new status, Exhaust, blocks technics.
- The classes:
  - Warrior: melee; Neutral, elements on the weapon.
  - Archer: ranged; Neutral, elements on the ammo.
  - Paladin: melee; Neutral, Holy, protection.
  - Mage: ranged; eight tier 1–2 elements.
  - Priest: ranged; Holy, healing, buffs.
  - Shaman: ranged; Earth, Dark, Ghost, debuffs.
  - Alchemist: melee and ranged; Fire, Earth, Water, items.
  - Assassin: melee; Neutral, Shadow, debuffs, burst.
  - Monk: melee; Neutral, elements through chakra, combos.
- Eight equipment slots: right hand, left hand, head, chest, legs, feet,
  cape, accessory.
- Two-handed weapons (bow, staff, greatsword, knuckles) take both hands.
  Only the Assassin wields two different weapons.
- **MP exceptions:** Identify stays at 0 MP; fleeing is a monster technic or
  a story event, never a hero's. Technics cost less than spells, so class
  base MP goes up.
- **Element choice by class:**
  - Warrior, before a fight: enchanted swords only a Warrior may wield,
    no MP;
  - Archer, before and during a fight: infinite ammo matching the weapon
    (arrows, bolts, darts), switched through the Item command;
  - Monk, during a fight: one chakra technic per element, costing MP and
    draining MP while it lasts.
- **Monk:** technics in sequence each give the next a bonus, and any other
  action breaks the chain. Some technics leave stacks on foes. A self-only
  Berserk, 30 s, has ATB +25% and stacks with Haste.
- **Alchemist:** crafts ingredients and items out of battle (no MP) and
  throws items. Skills that consume crafted items cost MP.
- **Range:** with a melee ally alive, ranged characters are picked less by
  monsters. Melee leans to HP and defense, ranged to MP and resistance.

**Modes kept apart:**
- Story heroes play only the story, and Online characters only Online.
- Items and money stay in the mode that earned them. The inventory and money
  are one per account per mode, shared by that mode's characters. A Unique
  drops once per account per mode. The player's wiki stays per account.
- Story progress unlocks sets of Online zones, visited or not.
- Online flow: login, then character selection or creation (5 slots; name
  and class; level 1 / Mastery 0), then play.
  - A player may play up to 3 characters at once. In the party window they
    pick which of them join a party with others; the rest leave.
  - A party is 3, and some instances allow 4, 6 or 8.
  - No class may repeat in a party of 3 or 4; a party of 6 or 8 may have 2
    of one class.
- Online characters place their attribute points by hand, with the same
  total per level as the class's hero. An option grows them like the hero.

## Consequences

- The licence grid, the permission/obtain split, the recruits' shared tree
  and level-based `learns` go away when this is built. The Magic and Technic
  shops (closed today) become class trainers.
- The current heroes' skills will move into their class trees. Accounts are
  wiped before launch, so there is no save conversion.
- Still open:
  - each class's tree and numbers;
  - the trainer and reset prices.
- Noted for balancing and not applied yet:
  - a boss growing more resistant to a status each time it lands;
  - more generic level options (+accuracy, +1 hit on the same target).
