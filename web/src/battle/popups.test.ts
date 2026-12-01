import { describe, expect, test } from 'vitest'

import type { BattleEvent } from '../protocol/generated/BattleEvent.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'
import {
  effectsOf,
  isText,
  NUMBER_GAP_MS,
  NUMBER_MS,
  schedule,
  TEXT_MS,
  wordOf,
  type Popup,
} from './popups.ts'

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

function hit(action: string): BattleEvent[] {
  return [
    { type: 'action_started', actor: 0, action, item: null, targets: [1], mpSpent: 0 },
    {
      type: 'damaged',
      target: 1,
      amount: 9,
      critical: false,
      distracted: false,
      guarded: false,
      affinity: null,
      element: null,
    },
  ]
}

const blow = (amount: number): BattleEvent => ({
  type: 'damaged',
  target: 1,
  amount,
  critical: false,
  distracted: false,
  guarded: false,
  affinity: null,
  element: null,
})

describe('effectsOf', () => {
  test('damage numbers carry the element of the action that dealt them', () => {
    expect(effectsOf(1, hit('fire'), catalog).popups[0]).toHaveProperty('element', 'fire')
    expect(effectsOf(1, hit('attack'), catalog).popups[0]).not.toHaveProperty('element')
  })

  test('an immune hit shows the word alone, in the element’s color, never a 0', () => {
    const events = hit('fire').map((e) =>
      e.type === 'damaged' ? { ...e, amount: 0, affinity: 'immune' as const } : e,
    )

    expect(effectsOf(1, events, catalog).popups).toEqual([
      { key: '1-1', target: 1, kind: 'immune', element: 'fire' },
    ])
  })

  test('a hit the element made stronger says Weak after its number', () => {
    const events = hit('fire').map((e) =>
      e.type === 'damaged' ? { ...e, affinity: 'weak' as const } : e,
    )

    expect(effectsOf(1, events, catalog).popups.map((p) => p.kind)).toEqual(['damage', 'weak'])
  })

  test('several blows on one target show each, then a combo that grows with them', () => {
    const events = [...hit('attack'), blow(11), blow(5)]
    const shown = effectsOf(1, events, catalog).popups.map((p) => [
      p.kind,
      'amount' in p && p.amount,
    ])
    expect(shown).toEqual([
      ['damage', 9],
      ['damage', 11],
      ['damage', 5],
      ['total', 20],
      ['total', 25],
    ])
  })

  test('a blow of a weapon’s element takes its color, though the action has none', () => {
    const events = hit('attack').map((e) =>
      e.type === 'damaged' ? { ...e, element: 'lava' as const } : e,
    )
    expect(effectsOf(1, events, catalog).popups[0]).toHaveProperty('element', 'lava')
  })

  test('a single blow has no sum', () => {
    expect(effectsOf(1, hit('attack'), catalog).popups.map((p) => p.kind)).toEqual(['damage'])
  })

  test('a resisted status names the status', () => {
    const resisted: BattleEvent[] = [{ type: 'status_resisted', target: 1, status: 'poison' }]
    const [popup] = effectsOf(1, resisted, catalog).popups

    expect(popup !== undefined && isText(popup) ? wordOf(popup) : null).toEqual({
      id: 'ui-popup-status-resisted',
      status: 'ui-status-poison',
    })
  })

  test('an applied status shows its name over the target', () => {
    const slept: BattleEvent[] = [{ type: 'status_applied', target: 1, status: 'sleep' }]

    expect(effectsOf(1, slept, catalog).popups).toEqual([
      { key: '1-0', target: 1, kind: 'status', status: 'sleep' },
    ])
  })

  test('a theft names the item taken over the one robbed', () => {
    const robbed: BattleEvent[] = [{ type: 'stole', actor: 3, target: 0, item: 'potion' }]
    const [popup] = effectsOf(1, robbed, catalog).popups

    expect(popup).toEqual({ key: '1-0', target: 0, kind: 'stolen', item: 'potion' })
    expect(popup !== undefined && isText(popup) ? wordOf(popup) : null).toEqual({
      id: 'ui-popup-stolen',
      item: 'item-potion',
    })
  })

  test('an action paralysis makes fail says so over its user', () => {
    const stuck: BattleEvent[] = [
      { type: 'action_failed', actor: 3, action: 'bite', item: null, reason: 'paralyzed' },
    ]

    expect(effectsOf(1, stuck, catalog).popups).toEqual([
      { key: '1-0', target: 3, kind: 'paralyzed' },
    ])
  })

  test('a thief knocked out before running away shows the item taken back', () => {
    const felled: BattleEvent[] = [
      { type: 'knocked_out', combatant: 3 },
      { type: 'recovered', combatant: 3, item: 'potion' },
    ]

    expect(effectsOf(1, felled, catalog).popups).toEqual([
      { key: '1-1', target: 3, kind: 'recovered', item: 'potion' },
    ])
  })
})

const number: Popup = { key: 'n', target: 1, kind: 'damage', amount: 9 }
const word = (key: string, target = 1): Popup => ({ key, target, kind: 'miss' })
const delays = (popups: Popup[], now: number, freeAt: Map<number, number>) =>
  Object.fromEntries(schedule(popups, now, freeAt).map((t) => [t.popup.key, t.delay]))

const total = (key: string, blowKey: string, last: boolean): Popup => ({
  key,
  target: 1,
  kind: 'total',
  amount: 9,
  sums: { with: blowKey, hits: 2, last },
})

describe('schedule', () => {
  test('words wait for the number, then come one at a time', () => {
    expect(delays([word('a'), number, word('b')], 0, new Map())).toEqual({
      n: 0,
      a: NUMBER_MS,
      b: NUMBER_MS + TEXT_MS,
    })
  })

  test('numbers over one combatant come one after the other', () => {
    const second: Popup = { ...number, key: 'm' }
    const elsewhere: Popup = { ...number, key: 'o', target: 2 }
    expect(delays([number, second, elsewhere, word('a')], 0, new Map())).toEqual({
      n: 0,
      m: NUMBER_GAP_MS,
      o: 0,
      a: NUMBER_GAP_MS + NUMBER_MS,
    })
  })

  test('a combo shows with its blow and gives way to the next', () => {
    const second: Popup = { ...number, key: 'm' }
    const timed = schedule(
      [number, second, total('t1', 'n', false), total('t2', 'm', true)],
      0,
      new Map(),
    )
    const at = Object.fromEntries(timed.map((t) => [t.popup.key, [t.delay, t.lasts]]))
    expect(at['t1']).toEqual([0, NUMBER_GAP_MS])
    expect(at['t2']).toEqual([NUMBER_GAP_MS, NUMBER_MS])
  })

  test('each combatant has its own line, kept across updates', () => {
    const freeAt = new Map<number, number>()
    expect(delays([word('a'), word('b', 2)], 0, freeAt)).toEqual({ a: 0, b: 0 })
    expect(delays([word('c')], 100, freeAt)).toEqual({ c: TEXT_MS - 100 })
    expect(delays([word('d')], 5000, freeAt)).toEqual({ d: 0 })
  })
})
