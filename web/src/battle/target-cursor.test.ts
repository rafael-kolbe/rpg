import { describe, expect, test } from 'vitest'

import { moveTarget, type Spot } from './target-cursor.ts'

// Two columns of enemies: a (x 4, rows 0 and 2) and b (x 5, row 1).
const spots: Spot<string>[] = [
  { target: 'a-top', x: 4, y: 0 },
  { target: 'b-mid', x: 5, y: 1 },
  { target: 'a-low', x: 4, y: 2 },
]

describe('moveTarget', () => {
  test('up and down change row, left and right change column', () => {
    expect(moveTarget(spots, 'a-top', 'down')).toBe('b-mid')
    expect(moveTarget(spots, 'b-mid', 'down')).toBe('a-low')
    expect(moveTarget(spots, 'a-top', 'right')).toBe('b-mid')
    expect(moveTarget(spots, 'b-mid', 'left')).toBe('a-top')
  })

  test('past the edge the cursor wraps to the far side', () => {
    expect(moveTarget(spots, 'a-low', 'down')).toBe('a-top')
    expect(moveTarget(spots, 'b-mid', 'right')).toBe('a-top')
  })

  test('a lone target keeps the cursor', () => {
    expect(moveTarget([{ target: 'x', x: 0, y: 0 }], 'x', 'up')).toBe('x')
  })
})
