import { describe, expect, it } from 'vitest'

import type { PieceView } from '../../protocol/generated/PieceView.ts'
import type { SetView } from '../../protocol/generated/SetView.ts'
import { wornEffects } from './worn-effects.ts'

const piece = (over: Partial<PieceView>): PieceView => ({
  slot: 'head',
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
  ...over,
})

const windrunner: SetView = {
  id: 'windrunner',
  pieces: ['cap', 'boots'],
  stats: { agility: 6 },
  passives: [],
  bounties: [],
}

describe('wornEffects', () => {
  it('fights bare-handed at full damage against every size', () => {
    expect(wornEffects({}, {})).toEqual({
      vsSize: [100, 100, 100],
      accuracy: null,
      bonus: { stats: {}, passives: [], bounties: [] },
    })
  })

  it('takes the weapon size damage and base hit, and leaves the main numbers out', () => {
    const sword = piece({
      slot: 'right_hand',
      vsSize: [75, 100, 75],
      stats: { attack: 40, accuracy: 100, criticalChance: 3 },
    })
    const effects = wornEffects({ right_hand: 'sword' }, { sword })
    expect(effects.vsSize).toEqual([75, 100, 75])
    expect(effects.accuracy).toBe(100)
    expect(effects.bonus.stats).toEqual({ criticalChance: 3 })
  })

  it('adds up the pieces and a set only when it is worn whole', () => {
    const cap = piece({ stats: { defense: 6, agility: 2 }, set: windrunner })
    const boots = piece({ slot: 'feet', stats: { agility: 1 }, set: windrunner })
    expect(wornEffects({ head: 'cap' }, { cap, boots }).bonus.stats).toEqual({ agility: 2 })
    expect(wornEffects({ head: 'cap', feet: 'boots' }, { cap, boots }).bonus.stats).toEqual({
      agility: 9,
    })
  })
})
