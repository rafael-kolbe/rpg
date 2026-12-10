# 0067 — Precision, Evasion and the perfect dodge

- **Status:** accepted
- **Date:** 2026-12-09

## Context

A physical blow's chance was the weapon's accuracy plus a quarter of
Dexterity against Agility, less the armor's evasion percent, between 25%
and 100%. Dexterity and Agility barely mattered, a point of gear evasion
was worth a whole percent, and spells could never be avoided.

## Decision

- **Precision** = Dexterity + Luck/4 + points (gear, weapon masteries 4–20,
  Eagle Eye), times the **weapon kind's base hit** (`WeaponKind::accuracy`:
  dagger and katar 110%, bow and blowpipe 105%, sword, spear and knuckle
  100%, staff and mace 95%, greatsword and crossbow 90%, axe 85%). The
  per-piece `accuracy` is gone; a common that traded Attack for +5 hit
  gives +12 Precision instead. Blind halves Precision.
- **Evasion** = Agility + Luck/4 + points (leather and buckler pieces, gear
  effects, Light Step).
- **Hit chance** (`damage::hit_chance_bp`), d = Precision − Evasion: 92%
  at 0, +0.1% a point above (100% at +80), −0.4% a point below, floored
  at 50% (−105).
- **Perfect dodge**: a second roll after a blow or a damaging spell from
  the other side lands: Luck × 0.04% + 0.25% a gear point
  (`perfectDodge`, very rare), at most 25%. A target that cannot move does
  neither. It is the only way to avoid a spell. A new `Dodged` event shows
  "Perfect dodge".
- **Monsters** get Dexterity, Agility and Luck of the average hero of
  their level, within ±20% of their own character (the injured Lich keeps
  its −65%), natural Precision of 0.4 × their level (what a hero draws from gear and
  masteries) and natural Evasion of 0.2 × their level: their Agility already
  follows the heroes', who raise it more than Dexterity, so an average hero
  lands about 90% of its blows on a monster of its level.

## Consequences

- Agility and Dexterity now decide fights between foes of different
  levels: a party far below a monster misses about a quarter of its blows.
- The campaign bot's 8 seeds still finish the arc, with 35 defeats
  instead of 30 (per seed 1, 0, 5, 4, 4, 6, 11, 4).
- Agility moves the ATB gauge only a little at low values, so the monster
  changes hardly change the pace.
