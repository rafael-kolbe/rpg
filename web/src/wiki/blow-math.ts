import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'

/**
 * Uses of the action it takes to bring `hp` down, by its average (the
 * server's, hit chance and criticals in); `null` when it never does.
 */
export function usesToFall(hp: number, steps: BlowSteps): number | null {
  return steps.average <= 0 ? null : Math.ceil(hp / steps.average)
}
