import { describe, expect, test } from 'vitest'

import type { BattleEvent } from '../protocol/generated/BattleEvent.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'
import { soundsOf } from './battle-sounds.ts'

const info = {
  target: 'single_enemy',
  mpCost: 0,
  targetsKnockedOut: false,
  mpPerTarget: false,
  modifiers: {},
  melee: false,
  numbers: {},
} as const
const catalog: Catalog = {
  actions: {
    attack: { ...info, category: 'attack', element: null },
    fire: { ...info, category: 'magic', element: 'fire' },
  },
  items: {},
  menu: { magic: [], technic: [], items: [] },
}

const started = (action: string): BattleEvent => ({
  type: 'action_started',
  actor: 0,
  action,
  item: null,
  targets: [1],
  mpSpent: 0,
})
const damaged = (critical = false, guarded = false): BattleEvent => ({
  type: 'damaged',
  target: 1,
  amount: 10,
  critical,
  distracted: false,
  guarded,
  affinity: null,
  element: null,
})

const struck = (affinity: 'weak' | 'resist' | 'immune'): string[] =>
  soundsOf(
    [
      started('fire'),
      {
        type: 'damaged',
        target: 1,
        amount: 10,
        critical: false,
        distracted: false,
        guarded: false,
        affinity,
        element: null,
      },
    ],
    catalog,
  )
const sounds = (event: BattleEvent): string[] => soundsOf([event], catalog)

describe('soundsOf', () => {
  test('a blow hits, a critical hits harder, a spell sounds like its element', () => {
    expect(soundsOf([started('attack'), damaged()], catalog)).toEqual(['hit'])
    expect(soundsOf([started('attack'), damaged(true)], catalog)).toEqual(['critical'])
    expect(soundsOf([started('fire'), damaged(), damaged()], catalog)).toEqual(['fire'])
  })

  test('chimes when the player gives a command, not when anyone acts', () => {
    const queued: BattleEvent = { type: 'action_queued', actor: 3, action: 'attack', item: null }
    const chosen: BattleEvent = { type: 'command_chosen', actor: 0, action: 'attack', item: null }

    expect(soundsOf([queued], catalog)).toEqual([])
    expect(soundsOf([chosen], catalog)).toEqual(['command'])
  })

  test('the element’s effect adds its sound, and an immune hit only rings', () => {
    expect(struck('weak')).toEqual(['fire', 'weak'])
    expect(struck('resist')).toEqual(['fire', 'resist'])
    expect(struck('immune')).toEqual(['immune'])
  })

  test('restored HP and MP sound different, and so do a miss and a resisted status', () => {
    expect(sounds({ type: 'healed', target: 0, amount: 10 })).toEqual(['heal'])
    expect(sounds({ type: 'mp_restored', target: 0, amount: 10 })).toEqual(['mp'])
    expect(sounds({ type: 'missed', target: 1 })).toEqual(['miss'])
    expect(sounds({ type: 'dodged', target: 1 })).toEqual(['miss'])
    expect(sounds({ type: 'status_resisted', target: 1, status: 'poison' })).toEqual(['resist'])
    expect(sounds({ type: 'status_immune', target: 1, status: 'poison' })).toEqual(['immune'])
  })

  test('a guarded blow clanks over the hit', () => {
    expect(soundsOf([started('attack'), damaged(false, true)], catalog)).toEqual(['hit', 'guard'])
  })
})
