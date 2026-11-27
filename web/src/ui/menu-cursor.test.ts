import { describe, expect, it } from 'vitest'

import { moveCursor } from './menu-cursor.ts'

// 3 columns:  0 1 2
//             3 _ 5
//             6 7 _
const grid = [true, true, true, true, false, true, true, true, false]

describe('moveCursor', () => {
  it('changes column with left and right, row by row', () => {
    expect(moveCursor(grid, 3, 0, 'right')).toBe(1)
    expect(moveCursor(grid, 3, 2, 'right')).toBe(3)
    expect(moveCursor(grid, 3, 3, 'right')).toBe(5)
    expect(moveCursor(grid, 3, 0, 'left')).toBe(7)
  })

  it('changes row with up and down, keeping the column', () => {
    expect(moveCursor(grid, 3, 0, 'down')).toBe(3)
    expect(moveCursor(grid, 3, 6, 'down')).toBe(0)
    expect(moveCursor(grid, 3, 2, 'up')).toBe(5)
  })

  it('skips gaps and stays put with nowhere to go', () => {
    expect(moveCursor(grid, 3, 1, 'down')).toBe(7)
    expect(moveCursor([true, false, false], 3, 0, 'down')).toBe(0)
    expect(moveCursor([true], 1, 0, 'right')).toBe(0)
  })

  it('moves through a plain list with up and down', () => {
    expect(moveCursor([true, true, true], 1, 2, 'down')).toBe(0)
    expect(moveCursor([true, false, true], 1, 0, 'down')).toBe(2)
  })
})
