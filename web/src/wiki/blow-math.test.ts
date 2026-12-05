import { describe, expect, test } from 'vitest'

import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'
import { usesToFall } from './blow-math.ts'

const steps = (average: number): BlowSteps => ({ average }) as BlowSteps

describe('usesToFall', () => {
  test('rounds the uses up', () => {
    expect(usesToFall(250, steps(100))).toBe(3)
    expect(usesToFall(200, steps(100))).toBe(2)
  })

  test('never, when the action deals nothing', () => {
    expect(usesToFall(200, steps(0))).toBeNull()
  })
})
