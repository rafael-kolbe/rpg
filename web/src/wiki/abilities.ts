import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiAction } from '../protocol/generated/WikiAction.ts'

/**
 * The wiki's abilities: technics and spells only. Plain attacks and what an
 * item does stay in the data (an item's page reads its action) but are not
 * abilities.
 *
 * @example
 * abilitiesOf(wiki) // → Heavy Strike, Fire Bolt… never Attack or a potion
 */
export function abilitiesOf(wiki: Wiki): WikiAction[] {
  return wiki.actions.filter((a) => a.category === 'technic' || a.category === 'magic')
}
