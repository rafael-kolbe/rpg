import { describe, expect, test } from 'vitest'

import { cardScale, cellOf } from './formation.ts'

const cells = (count: number) =>
  Array.from({ length: count }, (_, i) => {
    const { column, row } = cellOf(count, i)
    return `${'ABC'[column]}${row + 1}`
  }).join(' ')

describe('cellOf', () => {
  test('places each count on its fixed cells', () => {
    expect(cells(1)).toBe('A3')
    expect(cells(4)).toBe('A1 A5 B2 B4')
    expect(cells(8)).toBe('A1 A2 A4 A5 B2 B3 B4 C3')
  })

  test('never puts two combatants on one cell, up to the full grid', () => {
    for (let count = 1; count <= 15; count++) {
      const used = cells(count).split(' ')
      expect(new Set(used).size).toBe(count)
    }
    expect(cells(15).split(' ')).toHaveLength(15)
  })
})

describe('cardScale', () => {
  test('draws small fights larger', () => {
    expect(cardScale(2)).toBeGreaterThan(cardScale(5))
    expect(cardScale(5)).toBeGreaterThan(cardScale(8))
  })
})
