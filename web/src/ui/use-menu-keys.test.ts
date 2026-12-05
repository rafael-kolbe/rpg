import { describe, expect, test } from 'vitest'

import { menuKeyOf } from './use-menu-keys.ts'

describe('menuKeyOf', () => {
  test('maps the arrows, Enter/Z and Escape/X/Backspace', () => {
    expect(menuKeyOf('ArrowLeft', false)).toBe('left')
    expect(menuKeyOf('z', false)).toBe('confirm')
    expect(menuKeyOf('Enter', false)).toBe('confirm')
    expect(menuKeyOf('Backspace', false)).toBe('cancel')
    expect(menuKeyOf('X', false)).toBe('cancel')
    expect(menuKeyOf('PageDown', false)).toBe('hero-next')
  })

  test('ignores keys menus do not use', () => {
    expect(menuKeyOf('k', false)).toBeNull()
    expect(menuKeyOf('Shift', true)).toBeNull()
  })

  test('movement repeats, a held confirm says so, other held keys fire once', () => {
    expect(menuKeyOf('ArrowDown', true)).toBe('down')
    expect(menuKeyOf('Enter', true)).toBe('confirm-held')
    expect(menuKeyOf('c', true)).toBe('held')
  })
})
