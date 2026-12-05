# 0052 — The damage calculator, step by step

- **Status:** accepted
- **Date:** 2026-12-05
- **Revises:** 0042 (the calculator's Damage × Level chart)

## Context

The wiki's calculator drew a Damage × Level curve from the battle's
preview (`engine::preview_against`). The preview leaves out what the
player wants to check when tuning a build: the attacker's bonuses
(element boosts, buffs, passives), the target's cuts, criticals and echoes,
the size table for a spell-less view. A skill was always taken with its
damage options, and the Mastery's passives never counted. The author asked
to drop the chart and show instead how the number comes out, a full Mastery
build, what the monster does back, and the blow against every monster.

## Decision

- **One source for the numbers:** `strike` (`crates/engine/src/effects.rs`)
  is split. `Battle::math_of` takes the blow up to its rolls (attack,
  defense, bonuses, size, weakness, element, barrier, cut); `strike` rolls on
  that. `engine::explain_against` reads the same numbers into `BlowSteps`
  (min and max of the roll, the chance to land, a critical's or an echo's
  chance and damage), so the calculator can never part ways with a battle.
  `preview_against` is gone.
- **The query** (`POST /api/wiki/damage`, `crates/protocol/src/damage.rs`)
  carries the Mastery build (each skill and the option of each level), and
  the skill used must be in it.
- **The answer** (`DamageReport`): the build's numbers (Attack, Magic
  Attack, HP, Defense, Magic Defense, Mastery points spent of 90), the blow
  step by step, each of the chosen monster's attacks against the hero, and
  the blow against every monster.
- **The page** (`web/src/wiki/`): the Mastery build by path, folded; the
  steps as a table, only those that change something; the monster's attacks
  and every monster as sortable tables, with the uses it takes to bring the
  other down (the average with the chance to land and a critical or echo,
  `blow-math.ts`).
- The equipment page shows a weapon's damage by size (small, medium,
  large), beside its Base hit %.

## Consequences

- The monster is fresh (no buffs, no statuses); the hero has its Mastery
  passives but no buffs.
- The player's wiki lists only the monsters the account knows in the
  "against every monster" table.
