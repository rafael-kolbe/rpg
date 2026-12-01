# 0041 — A Burn's pulse is Fire damage

- **Status:** accepted
- **Date:** 2026-11-30

## Context

A Burn took its potency every 3 s as "damage nothing softens", reported like
a Poison pulse. The author pointed out that it burns: it is Fire, so a Magic
Barrier should halve it and the elemental table should weigh it.

## Decision

- The pulse is `potency` of Fire damage (`Battle::burn` in
  `crates/engine/src/effects.rs`), softened by Magic Defense like a spell
  (`× (512 − Magic Defense) / 512`, the Burn's own −20% counted), then the
  elemental table
  (weak takes more, resistant less, immune nothing, the same element drinks
  it in), a Magic Barrier (half) and whatever cuts Fire damage (an element
  ward, Arcane Barrier, a Protective Aura).
- A new event, `BurnDamaged { target, amount, affinity }`, replaces the
  Poison pulse event for it: the client shows a fire-colored number, the
  affinity word and a fire sound.
- It lasts 15 s (5 pulses); Eruption's +duration (+3 s, level 3) and
  ++duration (+6 s, level 5) stretch it, beside +status and ++status. On
  levels 2 and 4 it would tie with +effect (both are more burn damage, within
  2–7% at any Magic); beside +status it is a real choice: a surer burn or a
  longer one, which pays only in long fights.
- It stays a secondary blow: it sets off no Shadow Bind, electrified strike,
  reflection or counterattack, and never breaks a Freeze.
- Its pulse is `200 + 2 × Level + 3 × Magic` of the burner, at the action's
  strength in percent (Eruption and Volcano 100; Eruption's +effect +14% and
  ++effect +28%, a share that grows with the burner instead of a flat sum
  that fades), raised by Combustion and the burner's Fire boosts (Fire
  Mastery, gear), all fixed when it is placed.

## Poison, its opposite

Poison no longer takes 5% of max HP every 3 s (a boss lost as much as a rat,
100% of its HP over a minute). Each pulse, every **2 s**, takes
`5 + Level / 2 + 3 × Magic` of whoever poisoned: no element, no defense, no
Barrier. Little each time, for long, more in all: a story Archer's poison
over 60 s against a story Mage's burn over 15 s is 1,530 / 1,795 at level
15, 4,320 / 3,630 at 50, 7,650 / 5,815 at 99. Magic weighs ×3 in both, so in
the multiplayer a Poison build (Archer, Assassin) and a Burn build grow
alike with it; at the top a burn still does more a second, a poison more in
all. Poisoning monsters have little Magic (a Giant Rat 18 a pulse, a Viper
24). `poison_pulse` in `crates/engine/src/conditions.rs`; the Gambits weigh
it the same way.
