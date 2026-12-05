import { describe, expect, test } from 'vitest'

import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'
import { expectedDamage, usesToFall } from './blow-math.ts'

const steps = (patch: Partial<BlowSteps>): BlowSteps =>
  ({
    min: 90,
    max: 110,
    hits: 1,
    hitPercent: null,
    extra: null,
    immune: false,
    absorbs: false,
    ...patch,
  }) as BlowSteps

describe('expectedDamage', () => {
  test('takes the middle roll, every blow and the chance to land', () => {
    expect(expectedDamage(steps({}))).toBe(100)
    expect(expectedDamage(steps({ hits: 2, hitPercent: 50 }))).toBe(100)
  })

  test('a critical replaces the blow, an echo comes on top', () => {
    const extra = { echo: false, percent: 50, damagePercent: 200, min: 190, max: 210 }
    expect(expectedDamage(steps({ extra }))).toBe(150)
    expect(expectedDamage(steps({ extra: { ...extra, echo: true, min: 40, max: 60 } }))).toBe(125)
  })

  test('nothing on a target immune to it or that drinks it in', () => {
    expect(expectedDamage(steps({ immune: true }))).toBe(0)
    expect(expectedDamage(steps({ absorbs: true }))).toBe(0)
  })
})

describe('usesToFall', () => {
  test('rounds up, and never on no damage', () => {
    expect(usesToFall(250, steps({}))).toBe(3)
    expect(usesToFall(250, steps({ immune: true }))).toBeNull()
  })
})
