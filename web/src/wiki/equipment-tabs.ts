import type { Slot } from '../protocol/generated/Slot.ts'
import { wikiHref } from './wiki-route.ts'

/** The equipment list's tabs, in order: every slot (`null` is all of them). */
export const EQUIPMENT_TABS: readonly (Slot | null)[] = [
  null,
  'right_hand',
  'left_hand',
  'head',
  'chest',
  'legs',
  'feet',
  'cape',
  'accessory',
]

/**
 * The tab a list address opens (`?slot=chest`); all of them when it names
 * none or no slot there is.
 *
 * @example
 * slotTabOf('?slot=head') // → 'head'
 */
export function slotTabOf(search: string): Slot | null {
  const slot = new URLSearchParams(search).get('slot')
  return EQUIPMENT_TABS.find((tab) => tab !== null && tab === slot) ?? null
}

/**
 * The address of a tab of the equipment list.
 *
 * @example
 * equipmentTabHref(false, 'feet') // → '/wiki/equipment?slot=feet'
 */
export function equipmentTabHref(whole: boolean, slot: Slot | null): string {
  const list = wikiHref(whole, 'equipment')
  return slot === null ? list : `${list}?slot=${slot}`
}

/**
 * A tab's name: hands read as weapons and shields, the rest as their slot.
 *
 * @example
 * tabNameId('left_hand') // → 'ui-wiki-tab-left_hand'
 */
export function tabNameId(slot: Slot | null): string {
  if (slot === null) return 'ui-wiki-tab-all'
  return slot === 'right_hand' || slot === 'left_hand'
    ? `ui-wiki-tab-${slot}`
    : `ui-wiki-slot-${slot}`
}
