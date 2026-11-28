import { describe, expect, test } from 'vitest'

import { rawText } from './raw-text.ts'

describe('rawText', () => {
  test('writes an effect out, nested parts in parentheses', () => {
    expect(rawText({ type: 'physical_damage', power: 16, element: 'fire' })).toBe(
      'physical damage · power 16 · element fire',
    )
    expect(
      rawText({
        type: 'all_of',
        conditions: [{ type: 'alone' }, { type: 'user_hp_below', percent: 30 }],
      }),
    ).toBe('all of · conditions (alone, user hp below · percent 30)')
  })
})
