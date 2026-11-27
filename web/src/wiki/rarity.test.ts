import { describe, expect, test } from 'vitest'

import { dropBandOf } from './rarity.ts'

describe('dropBandOf', () => {
  test('labels each chance by its band', () => {
    expect(dropBandOf(10_000)).toBe('common')
    expect(dropBandOf(3000)).toBe('common')
    expect(dropBandOf(2999)).toBe('uncommon')
    expect(dropBandOf(1500)).toBe('uncommon')
    expect(dropBandOf(500)).toBe('semi_rare')
    expect(dropBandOf(200)).toBe('rare')
    expect(dropBandOf(1)).toBe('very_rare')
  })
})
