import { describe, expect, test } from 'vitest'

import { classNames } from './class-names.ts'
import { initialsOf } from './initials.ts'
import { basisPointsAsPercent, percentOf } from './percent.ts'
import { wrapIndex } from './wrap-index.ts'

describe('classNames', () => {
  test('joins truthy names and skips the rest', () => {
    expect(classNames('a', false, 'b', null, undefined, '')).toBe('a b')
  })
})

describe('percentOf', () => {
  test('clamps to 0–100 and guards a zero max', () => {
    expect(percentOf(30, 120)).toBe(25)
    expect(percentOf(150, 100)).toBe(100)
    expect(percentOf(-5, 100)).toBe(0)
    expect(percentOf(5, 0)).toBe(0)
  })
})

describe('initialsOf', () => {
  test('takes the first letter of the first two words', () => {
    expect(initialsOf('Goblin Archer')).toBe('GA')
    expect(initialsOf('Tauryen')).toBe('T')
  })

  test('skips lowercase connectives', () => {
    expect(initialsOf('Lobo da Floresta')).toBe('LF')
    expect(initialsOf('Abutre do Despenhadeiro')).toBe('AD')
  })

  test('splits hyphenated names', () => {
    expect(initialsOf('Caranguejo-de-Pedra')).toBe('CP')
    expect(initialsOf('Rã-Touro Gigante')).toBe('RT')
  })

  test('drops accents', () => {
    expect(initialsOf('Gosma Ácida')).toBe('GA')
    expect(initialsOf('Élan')).toBe('E')
  })

  test('falls back to every word when none is capitalized', () => {
    expect(initialsOf('  slime ')).toBe('S')
  })
})

describe('wrapIndex', () => {
  test('wraps past both ends and guards an empty list', () => {
    expect(wrapIndex(3, 3)).toBe(0)
    expect(wrapIndex(-1, 3)).toBe(2)
    expect(wrapIndex(1, 3)).toBe(1)
    expect(wrapIndex(7, 0)).toBe(0)
  })
})

describe('basisPointsAsPercent', () => {
  test('writes whole and fractional percents without trailing zeros', () => {
    expect(basisPointsAsPercent(10_000)).toBe('100%')
    expect(basisPointsAsPercent(2500)).toBe('25%')
    expect(basisPointsAsPercent(150)).toBe('1.5%')
    expect(basisPointsAsPercent(5)).toBe('0.05%')
    expect(basisPointsAsPercent(1)).toBe('0.01%')
  })
})
