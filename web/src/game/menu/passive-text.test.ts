import { describe, expect, it } from 'vitest'

import { translate } from '../../i18n/locales.ts'
import { bountyText, passiveText } from './passive-text.ts'

// Fluent wraps each placed value in isolation marks; the words are what count.
const t = (id: string, args?: Parameters<typeof translate>[2]) =>
  translate('en-US', id, args).replace(/[\u2068\u2069]/g, '')

describe('passiveText', () => {
  it('reads a boost to Burn as its damage and the others as damage on the afflicted', () => {
    expect(passiveText({ type: 'status_boost', status: 'burn', percent: 15 }, t)).toBe(
      'Burn Damage +15%',
    )
    expect(passiveText({ type: 'status_boost', status: 'poison', percent: 25 }, t)).toBe(
      'Damage on Foes with Poison +25%',
    )
  })

  it('leaves out the half of a drain that gives nothing', () => {
    expect(passiveText({ type: 'drain', hp: 6, mp: 0 }, t)).toBe('HP Drain 6%')
    expect(passiveText({ type: 'drain', hp: 4, mp: 2 }, t)).toBe('HP Drain 4%, MP Drain 2%')
  })

  it('names what a piece sets off and its chance', () => {
    expect(passiveText({ type: 'cast_when_hit', action: 'rend', percent: 6 }, t)).toBe(
      'Casts Rend When Hit (6%)',
    )
  })
})

describe('bountyText', () => {
  it('names the item, the race and the chance', () => {
    expect(bountyText({ race: 'beast', item: 'light-health-potion', chance: 500 }, t)).toBe(
      'Light Health Potion from Beasts (5%)',
    )
  })
})
