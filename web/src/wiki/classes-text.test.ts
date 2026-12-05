import { describe, expect, test } from 'vitest'

import { classesText } from './classes-text.ts'

const t = (id: string) => id

describe('classesText', () => {
  test('names the classes that may use the piece', () => {
    expect(classesText(t, ['archer', 'mage'], 4)).toBe('class-archer, class-mage')
  })

  test('says any when every class may', () => {
    expect(classesText(t, ['archer', 'mage', 'paladin', 'warrior'], 4)).toBe('ui-wiki-any-class')
  })

  test('is a dash when none may', () => {
    expect(classesText(t, [], 4)).toBe('—')
  })
})
