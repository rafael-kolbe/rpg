# 0051 — More skills, lighter prerequisites, guests with a Mastery

- **Status:** accepted
- **Date:** 2026-12-05
- **Revises:** 0035 (what a guest fights with)

## Context

The author had asked for prerequisites at levels 1 to 3, but with about 28
skills a class almost all of them sat at 3. The budget rule (with up to
three paths, every skill learned must fit in 90 points) had pushed them up,
and few skills meant few choices. The author asked for more skills:

- a Warrior good in any battle and any party;
- a Paladin that sustains the party's HP and MP, with a party buff whose
  charges block the next hostile status;
- more options in each Mage school, an elemental aura among them.

Corporal Merrick and Tobin fought as a Guard and a Soldier, NPC classes with
no tree and a fixed level 1 skill each.

## Decision

- **Prerequisites:** the second row of a tree asks level 1; the rest at most
  level 2; level 3 only on the steps to a main skill (about one in five).
- **29 new skills** (en and pt names in `locales/*/skills.ftl`):
  - **Warrior:** Sundering Blow, Ethereal Cut, Takedown, Sweeping Blow,
    Spellbreaker, Study the Foe, Steadfast Cry, and Second Wind (passive).
  - **Archer:** Homing Arrow, Mark the Prey, Stunning Bolt, Corrosive Dart,
    and Keen Eye (passive).
  - **Paladin:** Sacred Veil, Purification, Balm, Restoring Light, Serene
    Prayer, Meditation, and Merciful Blade (passive).
  - **Mage:** four auras (Ember, Tide, Gale, Stone), one support spell a
    school (Ignite, Healing Mist, Updraft, Stoneskin), and Channeling
    (passive).
- **The new skills are steps to the main ones**, so maxing every main skill
  still does not fit in 90 points. Learn all: Warrior 79, Archer 76,
  Paladin 78 (Mage 101, five paths). Max the main skills: 97, 95, 95, 126.
- **Engine:**
  - new statuses: Sacred Veil (charges, at most 4: each stops a hostile
    status with no roll), Element Aura (the element it names, carried in
    `Shape::status_element`), Serenity (MP every 3 s), Studied, Marked (from
    afar only), Steadfast, Impetus;
  - new `Shape` traits: `lower_defense` (the lower of Defense and Magic
    Defense) and `consumes_burn` (ends a Burn and adds to the blow a percent of what
    it had left to deal, its pulses to come counted as each would hit; on a
    target not burning, the blow deals half);
  - `Passive::Channel`: a chance to pay half the MP;
  - charge buffs (Sacred Veil, Impetus; a skill with `charges` at level 1)
    have no duration, they end with the last charge, and a level pattern of
    their own: −MP at levels 2 and 4; at 3, +1 charge or +1 target; at 5, +2
    charges or +2 targets (`more_target`, twice the MP). The same charges
    go to more allies or more charges to fewer (4 on 1, 3 on 2, 2 on 3, 1
    on 4). The status icon shows the charges left in its bottom right
    corner;
  - `Element::kin`: Fire and Lava, Water and Ice, Wind and Lightning, Earth
    and Shadow.
  - A skill's +effect raises its ignored Defense or the share of the Burn
    left it takes in.
  - A +status raises a Dispel's chance.
- **The Paladin heals and cleanses the party** (Purification, Balm,
  Restoring Light). `PLAN.md` had left these to the Priest. The Priest stays
  the main healer, with strong heals on others, Barrier and Haste.
- **Impetus** (Updraft, the Mage's Wind support), a speed buff of its own,
  not Haste (timed, the Priest's): 1 to 4 charges, each one ATB fill at
  Haste speed. A charge starts only on an
  empty gauge, so none is wasted on a gauge already half full; the Mage's own
  starts at once, its gauge just emptied. Haste and Impetus do not add up.
- **Guests:**
  - a guest fights with the Mastery it brings (`heroes.json`), plus any
    skills its scene names, at level 1;
  - a hero may have gambits of its own (`HeroDef::gambits`), used instead of
    its class's.
  - Merrick is a Paladin (Mastery 12) and Tobin a Warrior (Mastery 6).
  - The Guard and Soldier classes are gone.

## Consequences

- Chapter 1 balance held: the campaign bot still finishes every seed (4–16
  defeats, 78–102 min of battle). The Silver Harpy fight went from 90% to
  100% wins (34% HP left), with Merrick as a Paladin.
- `sandbox/mastery-new-skills-*.json` use every new skill at level 5.
- The Skills screen shows a guest's skills at their levels.
