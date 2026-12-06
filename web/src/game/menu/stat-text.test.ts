import { describe, expect, test } from 'vitest'

import { statValue } from './stat-text.ts'

describe('statValue', () => {
  test('puts the percent sign on a percent', () => {
    expect(statValue('criticalChance', 3)).toBe('3%')
    expect(statValue('hpPercent', 10)).toBe('10%')
  })

  test('leaves a plain number plain', () => {
    expect(statValue('agility', 2)).toBe('2')
  })
})
