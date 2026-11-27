import { describe, expect, test } from 'vitest'

import { rawText, scriptPhases } from './raw-text.ts'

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

describe('scriptPhases', () => {
  test('reads each phase and rule of a monster script', () => {
    const ai = {
      phases: [
        {
          fromHpPercent: 100,
          rules: [
            { when: { type: 'user_hp_below', percent: 30 }, act: { type: 'item', id: 'potion' } },
            { when: { type: 'always' }, weight: 3, act: { type: 'attack' } },
          ],
        },
      ],
    }

    expect(scriptPhases(ai)).toEqual([
      {
        fromHpPercent: 100,
        rules: [
          { when: 'user hp below · percent 30', act: 'potion', weight: 1 },
          { when: '', act: 'attack', weight: 3 },
        ],
      },
    ])
  })

  test('a monster without a script has no phases', () => {
    expect(scriptPhases(null)).toEqual([])
  })
})
