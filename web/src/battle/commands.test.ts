import { describe, expect, test } from 'vitest'

import { powerOf } from './commands.ts'

// Echoes the message id and its arguments, to check which one is picked.
const t = (id: string, args?: Record<string, unknown>) => `${id} ${JSON.stringify(args ?? {})}`

describe('powerOf', () => {
  test('names the power of one blow', () => {
    expect(powerOf(t, { power: 24, hits: 1 })).toBe('ui-power {"power":24}')
  })

  test('names the power of each of several blows', () => {
    expect(powerOf(t, { power: 24, hits: 2 })).toBe('ui-power-hits {"power":24,"hits":2}')
  })

  test('says nothing of an action that neither strikes nor heals', () => {
    expect(powerOf(t, { percent: 40 })).toBeUndefined()
    expect(powerOf(t, { power: 0 })).toBeUndefined()
  })
})
