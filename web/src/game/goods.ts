import type { ShopGood } from '../protocol/generated/ShopGood.ts'

/** Fluent message id of the name of an item, a piece of equipment or a tool. */
export function goodName(good: ShopGood): string {
  switch (good.type) {
    case 'item':
      return `item-${good.id}`
    case 'equipment':
      return `equipment-${good.id}`
    case 'tool':
      return `tool-${good.id}`
  }
}
