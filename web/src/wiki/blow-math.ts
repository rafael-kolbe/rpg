import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'

/** The middle of a roll's range. */
function middle(min: number, max: number): number {
  return Math.round((min + max) / 2)
}

/**
 * What one use of the action takes on average: every blow, its chance to
 * land, and a critical (or an echo) at its chance. A target immune to it,
 * or that drinks its element in, takes nothing.
 */
export function expectedDamage(steps: BlowSteps): number {
  if (steps.immune || steps.absorbs) return 0
  const plain = middle(steps.min, steps.max)
  const extra = steps.extra
  const lands = (steps.hitPercent ?? 100) / 100
  if (extra === null) return plain * steps.hits * lands
  const chance = extra.percent / 100
  const bonus = middle(extra.min, extra.max)
  // A critical replaces the blow; an echo comes on top of the spell.
  const blow = extra.echo ? plain + chance * bonus : (1 - chance) * plain + chance * bonus
  return blow * steps.hits * lands
}

/** Uses of the action it takes to bring `hp` down; `null` when it never does. */
export function usesToFall(hp: number, steps: BlowSteps): number | null {
  const each = expectedDamage(steps)
  return each <= 0 ? null : Math.ceil(hp / each)
}
