import { describe, expect, test } from 'vitest'

import { equipmentTabHref, slotTabOf, tabNameId } from './equipment-tabs.ts'

describe('slotTabOf', () => {
  test('opens the slot the address names', () => {
    expect(slotTabOf('?slot=chest')).toBe('chest')
  })

  test('opens every slot when the address names none or an unknown one', () => {
    expect(slotTabOf('')).toBeNull()
    expect(slotTabOf('?slot=tail')).toBeNull()
  })
})

describe('equipmentTabHref', () => {
  test('puts the slot in the list address', () => {
    expect(equipmentTabHref(true, 'right_hand')).toBe('/sandbox/wiki/equipment?slot=right_hand')
    expect(equipmentTabHref(false, null)).toBe('/wiki/equipment')
  })
})

describe('tabNameId', () => {
  test('names the hands as weapons and shields, the rest by slot', () => {
    expect(tabNameId(null)).toBe('ui-wiki-tab-all')
    expect(tabNameId('right_hand')).toBe('ui-wiki-tab-right_hand')
    expect(tabNameId('feet')).toBe('ui-wiki-slot-feet')
  })
})
