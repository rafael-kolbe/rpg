import type { ShopGood } from '../protocol/generated/ShopGood.ts'

/** Fluent message id of the name of an item, a piece of equipment, a tool or loot. */
export function goodName(good: ShopGood): string {
  switch (good.type) {
    case 'item':
      return `item-${good.id}`
    case 'equipment':
      return `equipment-${good.id}`
    case 'tool':
      return `tool-${good.id}`
    case 'loot':
      return `loot-${good.id}`
  }
}
