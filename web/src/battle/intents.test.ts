import { describe, expect, test } from 'vitest'

import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import type { IntentTarget } from '../protocol/generated/IntentTarget.ts'
import { intentMessage, targetLines } from './intents.ts'

function combatant(
  id: number,
  side: CombatantState['side'],
  target: IntentTarget | null = null,
): CombatantState {
  return {
    id,
    side,
    name: `c${id}`,
    level: 1,
    hp: 10,
    maxHp: 10,
    mp: 0,
    maxMp: 0,
    atb: 0,
    atbFull: 10_000,
    turn: 'charging',
    statuses: [],
    fled: false,
    playerControlled: side === 'party',
    rank: 'common',
    summoned: false,
    intent: target && { command: { type: 'action', id: 'bite' }, target },
    attack: 'attack',
    actions: [],
    analysis: null,
  }
}

describe('targetLines', () => {
  test('draws a line to each combatant an action will hit, none for itself', () => {
    const fallen = { ...combatant(2, 'party'), hp: 0 }
    const gone = { ...combatant(7, 'party'), fled: true }
    const all = [
      combatant(0, 'party'),
      combatant(1, 'party'),
      fallen,
      combatant(3, 'enemies', { type: 'one', target: 1 }),
      combatant(4, 'enemies', { type: 'side', side: 'party' }),
      combatant(5, 'enemies', { type: 'user' }),
      combatant(6, 'party', { type: 'one', target: 3 }),
      gone,
    ]
    expect(targetLines(all)).toEqual([
      { from: 3, to: 1, side: 'enemies', curved: false },
      { from: 4, to: 0, side: 'enemies', curved: false },
      { from: 4, to: 1, side: 'enemies', curved: false },
      { from: 4, to: 6, side: 'enemies', curved: false },
      { from: 6, to: 3, side: 'party', curved: false },
    ])
  })

  test('bends both lines of two combatants aiming at each other', () => {
    const lines = targetLines([
      combatant(0, 'party', { type: 'one', target: 1 }),
      combatant(1, 'enemies', { type: 'one', target: 0 }),
    ])

    expect(lines.map((line) => line.curved)).toEqual([true, true])
  })
})

describe('intentMessage', () => {
  test('names actions and items by their messages', () => {
    const target: IntentTarget = { type: 'user' }
    expect(intentMessage({ command: { type: 'action', id: 'bite' }, target })).toBe('action-bite')
    expect(intentMessage({ command: { type: 'item', id: 'potion' }, target })).toBe('item-potion')
  })
})
