import { describe, expect, test } from 'vitest'

import type { PieceView } from '../protocol/generated/PieceView.ts'
import type { ShopEntry } from '../protocol/generated/ShopEntry.ts'
import type { Slot } from '../protocol/generated/Slot.ts'
import { categoriesOf, categoryOf, groupOf } from './shop-categories.ts'

const piece = (slot: Slot): PieceView => ({
  slot,
  level: 1,
  rarity: 'common',
  stats: {},
  vsSize: null,
  weapon: null,
  armor: null,
  shield: null,
  passives: [],
  bounties: [],
  set: null,
  classes: [],
})

const entry = (good: ShopEntry['good'], slot?: Slot): ShopEntry => ({
  good,
  price: 10,
  owned: 0,
  piece: slot === undefined ? null : piece(slot),
  wearers: [],
})

describe('categoryOf', () => {
  test('puts items, tools and loot under their own tabs', () => {
    expect(categoryOf(entry({ type: 'item', id: 'potion' }))).toBe('items')
    expect(categoryOf(entry({ type: 'tool', id: 'rope' }))).toBe('tools')
    expect(categoryOf(entry({ type: 'loot', id: 'pelt' }))).toBe('loot')
  })

  test('sorts equipment by its kind', () => {
    const sword = entry({ type: 'equipment', id: 'sword' }, 'right_hand')
    if (sword.piece) sword.piece.weapon = 'sword'
    const mail = entry({ type: 'equipment', id: 'mail' }, 'chest')
    if (mail.piece) mail.piece.armor = 'metal'
    const buckler = entry({ type: 'equipment', id: 'buckler' }, 'left_hand')
    if (buckler.piece) buckler.piece.shield = 'light'
    const ring = entry({ type: 'equipment', id: 'ring' }, 'accessory')
    expect([sword, mail, buckler, ring].map(categoryOf)).toEqual([
      'weapon-sword',
      'armor-metal',
      'shield-light',
      'accessories',
    ])
    expect(categoriesOf([ring, buckler, sword, entry({ type: 'item', id: 'potion' })])).toEqual([
      'items',
      'weapon-sword',
      'shield-light',
      'accessories',
    ])
  })
})

describe('groupOf', () => {
  test('puts every kind under its heading', () => {
    expect(['items', 'weapon-axe', 'armor-metal', 'shield-light', 'tools'].map(groupOf)).toEqual([
      null,
      'weapons',
      'armor',
      'shields',
      'other',
    ])
    expect(groupOf(undefined)).toBeNull()
  })
})
