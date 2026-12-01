# 0034 — Loot, eight gear slots, gear levels, new consumables, a rule for monsters

- **Status:** accepted
- **Date:** 2026-11-28
- **Changes:** 0020 (the accessory slot) and the shop rule that selling gives
  half

## Context

The author wanted more to find and sell, gear that follows the classes, and
monster numbers rebalanced after the class and attribute rework (0030,
0031). Before this, the game had:
- six consumables;
- 20 pieces of equipment in three slots;
- drops that were almost only Potions;
- monster numbers set one by one.

## Decision

- **Consumables replaced:**
  - Light, normal and Strong Health and Mana Potions; Antidote; Revival
    Stone. Healing Pills stay as a quest item.
  - A potion restores a roll in its range, and the receiver's Vitality
    (Spirit) adds 1.5% every 5 points (it was 1%).
  - A spell's Mana Transfer gives exactly what it says.
  - Tauryen starts with 8 Light Health and 4 Light Mana Potions.
- **Loot** (`content/world/loot.json`): parts and trinkets only worth
  selling. Every monster leaves 1–3 kinds. Any shop buys loot at its price.
- **Collecting missions:** the board missions ask for a quest item of their
  monsters (`QuestGoal::Collect`). It drops only while the mission is taken
  and not complete (`MonsterDef::quest_drop`). The missions are Sewer Rats,
  Burrowood Goblins and Burrowood Wolves.
- **Eight slots:**
  - right hand, left hand, head, chest, legs, feet, cape, accessory.
  - Two-handed weapons (greatsword, spear, axe, bow, crossbow, staff) leave
    the left hand empty.
- **Gear kinds by class** (`ClassDef::gear`):
  - weapon kinds;
  - one armor kind (Metal, Leather, Fabric);
  - shield kinds (Heavy, Sturdy, Light).

  A piece's class list is gone: who wears it follows from its kind. Capes
  and accessories fit anyone.
- **Gear levels:**
  - base level 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66, 78, 91;
  - special pieces at 20, 35, 50, 65, 80, 95;
  - unique pieces at 99.

  Pieces up to 21 exist now, plus three Lv20 specials: 210 pieces, with a
  "runed" variant of each armor piece from Lv6 that trades Defense for
  Magic Defense.
- **Prices and drops:**
  - Every piece and item has a listed price. Any shop buys it back for a
    fifth.
  - Shops sell gear up to Lv15, at prices high enough that drops are the
    better way.
  - Capes and accessories are Rare at least and drop only.
  - Early monsters drop plain common pieces; bosses drop good ones often.
- **Monsters by rule:**
  - attributes `60 + 4.8 × level` times the role, keeping each monster's
    mix;
  - HP `3.2 × level^1.75` times role and size;
  - MP for five uses of the dearest skill.

  Bosses keep their hand-set HP and attributes. The Injured Lich and its
  summons are story numbers.
- Old saves do not read (the hero's gear changed shape) and start over;
  accounts are wiped before launch anyway.

## Consequences

- **The campaign bot:**
  - buys and wears the best piece it may for each slot and level;
  - keeps money for the inn and potions;
  - drinks light potions too.

  It finishes the arc on every seed tried, with numbers like before the
  change (0–6 defeats, about 55–80 minutes of battle).
- **The wiki:**
  - lists loot, and each piece's level, kind and price;
  - shows quest drops on monster pages, marked as dropping only during their
    mission.
- The Elemental Blade path needs an elemental weapon; the only one so far is
  the Lv20 special Ember Blade, very rare. A common elemental weapon is left
  for when the next region is made.
