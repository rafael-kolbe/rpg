import { describe, expect, test } from 'vitest'

import { moveInTree, type Cell } from './skill-cursor.ts'

const cells: Cell[] = [
  { id: 'a', column: 0, row: 0 },
  { id: 'b', column: 1, row: 0 },
  { id: 'c', column: 2, row: 0 },
  { id: 'd', column: 1, row: 1 },
  { id: 'e', column: 0, row: 3 },
]

describe('moveInTree', () => {
  test('left and right stay on the row', () => {
    expect(moveInTree(cells, 'a', 'right')).toBe('b')
    expect(moveInTree(cells, 'c', 'left')).toBe('b')
    expect(moveInTree(cells, 'd', 'right')).toBe('d')
  })

  test('up and down take the nearest row, then the nearest column', () => {
    expect(moveInTree(cells, 'b', 'down')).toBe('d')
    expect(moveInTree(cells, 'c', 'down')).toBe('d')
    expect(moveInTree(cells, 'd', 'down')).toBe('e')
    expect(moveInTree(cells, 'd', 'up')).toBe('b')
  })

  test('an edge keeps the cursor where it is', () => {
    expect(moveInTree(cells, 'a', 'up')).toBe('a')
  })
})
