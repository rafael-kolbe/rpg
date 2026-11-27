import { describe, expect, test } from 'vitest'

import { menuGrid } from './menu-grid.ts'

describe('menuGrid', () => {
  test('keeps every entry in its place, gaps for the unknown', () => {
    expect(menuGrid(['fire', 'ice', 'thunder', 'cure'], ['thunder', 'fire'])).toEqual([
      'fire',
      null,
      'thunder',
    ])
  })

  test('puts entries missing from the order at the end', () => {
    expect(menuGrid(['fire'], ['fire', 'dark-bolt'])).toEqual(['fire', 'dark-bolt'])
  })

  test('is empty for a hero who knows none', () => {
    expect(menuGrid(['fire', 'ice'], [])).toEqual([])
  })
})
