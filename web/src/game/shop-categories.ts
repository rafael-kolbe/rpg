import type { ShopEntry } from '../protocol/generated/ShopEntry.ts'

/** Weapon, armor and shield kinds in the order their tabs come. */
const KINDS = [
  'weapon-dagger',
  'weapon-sword',
  'weapon-greatsword',
  'weapon-spear',
  'weapon-axe',
  'weapon-mace',
  'weapon-staff',
  'weapon-knuckle',
  'weapon-katar',
  'weapon-bow',
  'weapon-crossbow',
  'weapon-blowpipe',
  'armor-metal',
  'armor-leather',
  'armor-fabric',
  'shield-heavy',
  'shield-sturdy',
  'shield-light',
]

/** Every tab a shop may show, in order. */
const ORDER = ['items', ...KINDS, 'armor', 'accessories', 'tools', 'loot']

/**
 * The tab a good goes under: items, tools and loot by what they are; a
 * weapon by its kind (`weapon-sword`), armor by its kind (`armor-metal`), a
 * shield by its kind (`shield-light`); capes and accessories together.
 *
 * @example
 * categoryOf({ good: { type: 'tool', id: 'rope' }, … }) // → 'tools'
 */
export function categoryOf(entry: ShopEntry): string {
  switch (entry.good.type) {
    case 'item':
      return 'items'
    case 'tool':
      return 'tools'
    case 'loot':
      return 'loot'
    case 'equipment': {
      const piece = entry.piece
      if (piece?.weapon) return `weapon-${piece.weapon}`
      if (piece?.shield) return `shield-${piece.shield}`
      if (piece?.armor) return `armor-${piece.armor}`
      return piece?.slot === 'cape' || piece?.slot === 'accessory' ? 'accessories' : 'armor'
    }
  }
}

/**
 * The tabs `entries` fill, in the shop's order.
 *
 * @example
 * categoriesOf(goods) // → ['items', 'weapon-sword', 'armor-metal']
 */
export function categoriesOf(entries: readonly ShopEntry[]): string[] {
  const used = new Set(entries.map(categoryOf))
  return ORDER.filter((category) => used.has(category))
}

/**
 * Fluent message id of a tab's name.
 *
 * @example
 * categoryName('weapon-sword') // → 'ui-shop-category-weapon-sword'
 */
export function categoryName(category: string): string {
  return `ui-shop-category-${category}`
}

/**
 * The heading a tab sits under in the shop's column: weapons, armor,
 * shields, or the rest. Items need none, nor `undefined` (no tab).
 *
 * @example
 * groupOf('weapon-axe') // → 'weapons'
 */
export function groupOf(category: string | undefined): string | null {
  if (category === undefined || category === 'items') return null
  if (category.startsWith('weapon-')) return 'weapons'
  if (category.startsWith('armor')) return 'armor'
  if (category.startsWith('shield-')) return 'shields'
  return 'other'
}
