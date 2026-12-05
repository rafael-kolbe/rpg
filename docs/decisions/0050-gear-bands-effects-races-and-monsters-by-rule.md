# 0050 — Gear bands with effects and sets; monster races; monsters by the heroes' rule

- **Status:** accepted
- **Date:** 2026-12-05
- **Revises:** 0049 (the interim weapon numbers), 0043 (the weapon-kind Attack multiplier)

## Context

0049 rebuilt hero HP, Attack and Defense but left the old equipment list on
interim numbers and the monsters on their old, reduced formulas: with hero HP
5–10× higher, the campaign bot finished chapter 1 without a single defeat. The
author asked for equipment bands (1, 15, 40, 75, 99) with many pieces per
band — a shop piece, common drops, semi-rare and rare drops with effects —
effects inspired by classic MMO cards and gear (damage against a race or a
size, a spell set off on a hit, drain…), monster races (12–20, Dragon among
them), closed sets from band 15, and every monster recalibrated from the
heroes' numbers.

## Decision

- **Bands:** a piece's level is its band's. Today's material tiers became the
  pieces of bands 1 and 15 (ids kept, so saves, chests and dialogues still
  point at them): the first tier of each band is the shop piece, the next two
  are commons (×1.3; the second trades a little Atk for critical chance or
  accuracy). New semi-rares (×1.6, one effect) and rares (×2.15, one or two
  effects) were added per weapon kind, plus shields, armor and accessories
  with effects. Each piece has its own Atk and M.Atk; the kind no longer
  multiplies them (it keeps size, accuracy and signature). Rares ×2.15, not
  ×2.0, so a band's rare still beats the next band's shop piece.
- **Effects** are `GearBonus` on a piece (attributes, max HP/MP %, critical
  damage, precision) and `engine::Passive`s, as the Mastery Tree's. New
  passives: damage against a race, a size or a boss; wards against a race or
  blows from afar; `AutoCast` (a basic attack sets off an action) and
  `CastWhenHit`, free of MP, announced by `BattleEvent::SetOff`; drain,
  thorns, thrift and triumph.
- **Sets** (`content/world/sets.json`): from band 15, semi-rare pieces that,
  all worn, add the set's bonus. Three for band 15, one per armor kind.
- **Races** (`engine::Race`, 15): every monster has one (`content-check`
  requires it); heroes are Humanoid. Humanoid holds everyone of two legs and
  two arms (bandits, goblins, dwarves, orcs, trolls, cyclopes) instead of a
  race for each kin, so a bane against people is one effect; Amorphous holds
  slimes and oozes; Winged Beast holds birds, harpies and bats.
- **Monsters by rule:** they use the heroes' Attack and Magic Attack, with a
  natural weapon (`weaponAttack`, `weaponMagicAttack`). Each monster's numbers
  come from the front-line hero at the level where the party meets it: a basic
  blow takes ~8% of its HP (6% at the very start, 10% from level 9), the
  strongest single spell ~11% (bosses ~30%), HP is ~4 of that hero's blows
  scaled by size and the party's size, and armor goes to the armored ones,
  magic armor to the mystic ones. The story's Water Elemental has its full
  Magic again.
- The shop sells only each band's shop pieces; the rest drop (commons at ~3%,
  semi-rares ~1–2%, rares ~0.3–0.5%, bosses more).

## Consequences

- Chapter 1 is harder: the bot finishes every seed, with 4–16 defeats it
  overcomes by training, and ~80–110 minutes of battle instead of ~40.
- The Water Elemental, at the party's level 16 with shop gear and no Mastery
  build, is won ~25% of the time (it is meant to be fled); the Silver Harpy
  ~90%.
- The chapter 1 sandbox scenarios carry the gear a player would have at their
  level, so they measure the same thing the rule targets.
- The client catalog still shows an action's base MP cost when Thrift lowers
  it in battle.
