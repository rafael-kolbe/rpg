import { describe, expect, test } from 'vitest'

import { menuOrder } from './menu-grid.ts'

describe('menuOrder', () => {
  test('keeps the menu order and leaves no gap for the unknown', () => {
    expect(menuOrder(['fire', 'ice', 'thunder', 'cure'], ['thunder', 'fire'])).toEqual([
      'fire',
      'thunder',
    ])
  })

  test('puts entries missing from the order at the end', () => {
    expect(menuOrder(['fire'], ['fire', 'dark-bolt'])).toEqual(['fire', 'dark-bolt'])
  })

  test('is empty for a hero who knows none', () => {
    expect(menuOrder(['fire', 'ice'], [])).toEqual([])
  })
})
