import { describe, expect, test } from 'vitest'

import type { WikiDrop } from '../protocol/generated/WikiDrop.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { droppersOf } from './loot.ts'

const drop = (id: string, chance: number): WikiDrop => ({
  kind: 'item',
  id,
  chance,
  min: 1,
  max: 1,
  rarity: 'common',
})
const monster = (id: string, loot: WikiDrop[]) => ({ id, loot }) as unknown as WikiMonster

describe('droppersOf', () => {
  test('finds who drops an item, most likely first', () => {
    const monsters = [
      monster('rat', [drop('potion', 1500)]),
      monster('slime', [drop('antidote', 3000)]),
      monster('goblin', [drop('potion', 1000), drop('potion', 2500)]),
    ]

    expect(
      droppersOf(monsters, 'item', 'potion').map((d) => [d.monster.id, d.drop.chance]),
    ).toEqual([
      ['goblin', 2500],
      ['rat', 1500],
      ['goblin', 1000],
    ])
    expect(droppersOf(monsters, 'equipment', 'potion')).toEqual([])
  })
})
