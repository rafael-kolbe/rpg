# 0042 — Heroes' Attack and a Power that multiplies it

- **Status:** accepted; the weights revised by 0049
- **Date:** 2026-12-01

## Context

Damage followed FF7: a base from Strength (or Dexterity, or Magic) and the
level, times the action's Power. Physical damage was weak: a weapon's Attack
added to Strength barely moved a base that grows with Strength × Level, and
in the campaign Rain's spells did almost all the damage. Adding the weapon to
the Power instead helped the basic attack but cut the strong technics.

## Decision

- **A hero's Attack** (`Stats::attack`, `Stats::magic_attack` in
  `crates/engine/src/stats.rs`): main attribute × 1.5 + secondary × 0.75 +
  level × 3 + weapon × 5 (revised below). Up close Strength then Dexterity; from afar
  Dexterity then Strength; spells Magic then Spirit (a staff's Attack
  counts). A Warrior at level 16 with a Steel Greatsword: 287.
- **Power multiplies it:** damage = Attack × (1 + Power / 10) × (512 −
  Defense) / 512 (`after_defense` in `crates/engine/src/damage.rs`). The
  basic attack has Power 0. Each point adds a tenth at any level; a Power
  added flat (Attack + Power × 10, tried first) made technics worth seven
  basic attacks at level 3 and a fifth more at level 99.
- **Powers rewritten** to keep each action's share of a basic attack:
  physical `0.625 × old − 10` (Heavy Strike 24 → 5, ×1.5), spells `2.5 × old
  − 10` (Fire Bolt 8 → 10, ×2); the Mastery Tree's steps alike (level 4
  twice level 2, level 5 three times). Actions that hit for less than a
  basic attack (darts, multi-hit arrow rains) floor at 0.
- **Monsters keep the old bases** (`Combatant::blow_attack`, enemies' side):
  physical `A + ⌊(A + Level) / 32⌋ × ⌊(A × Level) / 32⌋`, spells
  `1.5 × (Magic + Level)`. With the rewritten Powers their blows land as
  before: their damage was tuned to the game's HP. With the hero formula
  even Level × 3 alone outdid what most of them dealt. Monsters hold no
  weapon: the nine that had a `weaponAttack` got it in Strength (Dexterity
  for the Goblin Archer), the same damage, and `content-check` refuses one.

## Consequences

- Heroes deal 2–3× more than before; the bot's campaign fights are ~40%
  shorter and the damage is shared among the party (about a third each on
  the Plains and in the Ravines).
- The low-level monsters (Burrowood) fall in one or two blows; their HP is
  the next thing to tune. Defense and Magic Defense will be reviewed too.
- The wiki's **damage calculator** (`crates/protocol/src/damage.rs`,
  `POST /api/wiki/damage`) draws this Damage × Level for a class, its
  attributes (its own growth or placed by hand), gear, a skill and a monster
  (or a plain target), by the battle's preview (`engine::preview_against`),
  so the curve is always the game's own numbers. (Revised by 0052: the
  chart gave way to the blow step by step.)

## Revision: blows grow more, spells a little less

With the first weights (main × 1.5, other × 0.75, level × 3, weapon × 5 for
both) a level-99 Mage's Fire Bolt did 1.65× a Warrior's Heavy Strike: the
Mage ends with both Magic and Spirit at 255. Now a blow weighs main × 2,
other × 0.75, level × 4, weapon × 6 (a Warrior at level 16 with a Steel
Greatsword: 357), and a spell Magic × 1.5, Spirit × 0.5, level × 2.5, weapon
× 5. Physical damage grows ~25% and spells drop ~10%: Fire Bolt is 1.15× a
Heavy Strike at level 99, and below it at level 15. The bot's campaign: 1
defeat in 8 runs, ~30 min of battle each.

## Monster HP to match

Each monster's HP was raised by how much more a hero deals at the level the
party meets it (a Warrior with the best sword of that level, old formula
against new, through the monster's Defense), times 0.7: the Warrior's gain
outruns the Archer's and the spells' at low levels, and the bot's campaign
was half again slower with the full ratio. Goblin 10 → 35, Forest Wolf 25 →
90, Grosk 520 → 1,630, River Crocodile 750 → 1,505, Water Elemental 3,600 →
6,630, Silver Harpy 5,600 → 7,595, Injured Lich 14,000 → 41,165 (it starts
at 5,880, was 2,000). Monsters the bot never meets (the Ravines, the
Undercroft, the Den) took the level of their area. The bot's campaign: 8
defeats in 8 runs, ~48 min of battle each, as before the formula changed
(8 defeats, ~55 min).
