import { describe, expect, test } from 'vitest'

import { conditionText, targetText } from './behavior-text.ts'

/** Writes the message id and its arguments, to check what is asked for. */
const t = (id: string, args?: Record<string, string | number>) =>
  args === undefined ? id : `${id}(${Object.values(args).join(',')})`

describe('conditionText', () => {
  test('writes a condition with its numbers and names', () => {
    expect(conditionText({ type: 'user_hp_below', percent: 30 }, t)).toBe(
      'ui-wiki-when-user_hp_below(30)',
    )
    expect(conditionText({ type: 'lacks_status_for', status: 'barrier', actions: 3 }, t)).toBe(
      'ui-wiki-when-lacks_status_for(ui-status-barrier,3)',
    )
    expect(conditionText({ type: 'used_fewer_than', times: 1 }, t)).toBe('ui-wiki-when-used_once')
    expect(conditionText({ type: 'every_few_actions', min: 3, max: 3 }, t)).toBe(
      'ui-wiki-when-every_n_actions(3)',
    )
  })

  test('joins every condition of an all-of, and a drawn rule has none', () => {
    expect(
      conditionText(
        {
          type: 'all_of',
          conditions: [{ type: 'alone' }, { type: 'every_few_actions', min: 4, max: 6 }],
        },
        t,
      ),
    ).toBe('ui-wiki-when-alone ui-wiki-when-and ui-wiki-when-every_few_actions(4,6)')
    expect(conditionText({ type: 'always' }, t)).toBeNull()
  })
})

describe('targetText', () => {
  test('names whom a rule aims at', () => {
    expect(targetText({ type: 'user' }, t)).toBe('ui-wiki-pick-user')
    expect(targetText({ type: 'ally_named', name: 'monster-zombie' }, t)).toBe(
      'ui-wiki-pick-ally_named(monster-zombie)',
    )
  })
})
