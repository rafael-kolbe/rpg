import { describe, expect, test } from 'vitest'

import { monsterLabel } from './monster-name.ts'

const t = (id: string) => id.replace(/^monster-|^ui-wiki-tag-/, '')

describe('monsterLabel', () => {
  test('is the name alone for a monster without a note', () => {
    expect(monsterLabel(t, { name: 'monster-goblin', tag: null })).toBe('goblin')
  })

  test('adds the note in parentheses', () => {
    expect(monsterLabel(t, { name: 'monster-water-elemental', tag: 'ui-wiki-tag-campaign' })).toBe(
      'water-elemental (campaign)',
    )
  })
})
