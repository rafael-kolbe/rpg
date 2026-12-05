import { describe, expect, test } from 'vitest'

import type { TranslationArgs } from '../i18n/locales.ts'
import type { CombatantId } from '../protocol/generated/CombatantId.ts'
import { describeEvent } from './event-log.ts'

/** Writes the message id and its arguments, to check what is asked for. */
const t = (id: string, args?: TranslationArgs) =>
  args === undefined ? id : `${id}(${Object.values(args).map(String).join(',')})`
const name = (id: CombatantId) => `#${id}`

describe('describeEvent', () => {
  test('names the actor, the action and every target', () => {
    expect(
      describeEvent(
        {
          type: 'action_started',
          actor: 0,
          action: 'fire',
          item: null,
          targets: [2, 3],
          mpSpent: 6,
        },
        name,
        t,
      ),
    ).toBe('ui-log-action(#0,action-fire,#2, #3)')
  })

  test('tags a blow with what made it special', () => {
    const blow = {
      type: 'damaged' as const,
      target: 2,
      amount: 40,
      critical: false,
      distracted: false,
      guarded: false,
      affinity: null,
      element: null,
    }
    expect(describeEvent(blow, name, t)).toBe('ui-log-damage(#2,40,)')
    expect(describeEvent({ ...blow, critical: true, affinity: 'weak' }, name, t)).toBe(
      'ui-log-damage(#2,40, (ui-log-tag-critical, ui-log-tag-weak))',
    )
  })

  test('names a status and an outcome', () => {
    expect(describeEvent({ type: 'status_applied', target: 1, status: 'poison' }, name, t)).toBe(
      'ui-log-status-gain(#1,ui-status-poison)',
    )
    expect(describeEvent({ type: 'battle_ended', outcome: 'victory' }, name, t)).toBe(
      'ui-outcome-victory',
    )
  })

  test('skips the gauge bookkeeping', () => {
    expect(
      describeEvent({ type: 'action_queued', actor: 0, action: 'attack', item: null }, name, t),
    ).toBeNull()
  })
})
