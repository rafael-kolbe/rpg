import { describe, expect, test } from 'vitest'

import type { TranslationArgs } from '../i18n/locales.ts'
import type { WikiLevelOption } from '../protocol/generated/WikiLevelOption.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import {
  choiceTrait,
  optionTag,
  optionText,
  skillFacts,
  skillNumbersAt,
  traitExtras,
  traitFamily,
} from './skill-text.ts'

/** Writes the message id and its arguments, to check what is asked for. */
const t = (id: string, args?: TranslationArgs) =>
  args === undefined ? id : `${id}(${Object.values(args).map(String).join(',')})`

const option = (trait: WikiLevelOption['trait'], numbers = {}): WikiLevelOption => ({
  trait,
  numbers,
})

type Skill = Pick<WikiSkill, 'id' | 'kind' | 'heals' | 'levels'>
const strike: Skill = {
  id: 'heavy-strike',
  kind: 'technic',
  heals: false,
  levels: [[option('unlock', { power: 24, mp: 10 })], [option('less_mp', { mp: 3 })]],
}
const cure: Skill = { ...strike, id: 'cure', kind: 'magic', heals: true }
const toughness: Skill = {
  id: 'toughness',
  kind: 'passive',
  heals: false,
  levels: [[option('effect', { percent: 5 })], [option('effect', { percent: 12 })]],
}

describe('optionTag', () => {
  test("tags a choice by its trait, and a healing skill's damage as healing", () => {
    expect(optionTag(t, strike, option('more_damage'), 2)).toBe('ui-wiki-trait-tag-more_damage')
    expect(optionTag(t, cure, option('more_damage'), 2)).toBe('ui-wiki-trait-tag-more_heal')
    expect(optionTag(t, cure, option('less_mp'), 1)).toBe('ui-wiki-trait-tag-less_mp')
  })

  test('a passive is learned at its first level', () => {
    expect(choiceTrait(toughness, option('effect'), 0)).toBe('unlock')
    expect(optionTag(t, toughness, option('effect'), 0)).toBe('ui-wiki-trait-tag-unlock')
  })
})

describe('optionText', () => {
  test('the first level only says the skill is learned', () => {
    expect(optionText(t, strike, option('unlock', { power: 24 }), 0)).toBe('ui-wiki-trait-unlock')
  })

  test('an effect step reads through the skill, the rest through the trait', () => {
    expect(optionText(t, strike, option('more_effect', { charges: 2 }), 4)).toBe(
      'skill-heavy-strike.effect(2)',
    )
    expect(optionText(t, strike, option('less_mp', { mp: 3 }), 1)).toBe('ui-wiki-trait-less_mp(3)')
  })

  test("a passive's later level tells what it adds over the one before", () => {
    expect(optionText(t, toughness, option('effect', { percent: 12 }), 1)).toBe(
      'skill-toughness.effect(7)',
    )
  })
})

describe('skillFacts', () => {
  test('an active shows its power and MP; a passive nothing', () => {
    expect(skillFacts(t, strike)).toEqual(['ui-wiki-skill-power(24)', 'ui-wiki-skill-mp(10)'])
    expect(skillFacts(t, { ...strike, levels: [[option('unlock', { mp: 4 })]] })).toEqual([
      'ui-wiki-skill-mp(4)',
    ])
    expect(skillFacts(t, toughness)).toEqual([])
  })
})

describe('traitFamily', () => {
  test('groups the steps of a trait, healing apart', () => {
    expect(traitFamily('most_damage', false)).toBe('damage')
    expect(traitFamily('most_damage', true)).toBe('heal')
    expect(traitFamily('more_target', false)).toBe('target')
    expect(traitFamily('much_less_mp', true)).toBe('mp')
  })
})

describe('skillNumbersAt', () => {
  const passive: Pick<WikiSkill, 'kind' | 'levels'> = {
    kind: 'passive',
    levels: [16, 24, 32, 40, 48].map((percent) => [
      { trait: 'effect' as const, numbers: { percent } },
    ]),
  }
  const provoke: Pick<WikiSkill, 'kind' | 'levels'> = {
    kind: 'technic',
    levels: [
      [{ trait: 'unlock' as const, numbers: { mp: 10, percent: 70, seconds: 15 } }],
      [{ trait: 'effect' as const, numbers: { seconds: 5 } }],
      [
        { trait: 'target' as const, numbers: { mp: 5 } },
        { trait: 'status' as const, numbers: { percent: 10 } },
        { trait: 'less_mp' as const, numbers: { mp: 2 } },
      ],
      [{ trait: 'more_effect' as const, numbers: { seconds: 10 } }],
      [
        { trait: 'hit' as const, numbers: { hits: 1, mp: 4 } },
        { trait: 'critical' as const, numbers: { percent: 20 } },
      ],
    ],
  }

  test('reads a passive at its last level, whose numbers are the whole', () => {
    expect(skillNumbersAt(passive, [0])).toEqual({ percent: 16 })
    expect(skillNumbersAt(passive, [0, 0, 0])).toEqual({ percent: 32 })
  })

  test('adds an active skill steps over its first level', () => {
    expect(skillNumbersAt(provoke, [0, 0, 1])).toEqual({ mp: 10, percent: 80, seconds: 20 })
    expect(skillNumbersAt(provoke, [0, 0, 2, 0])).toEqual({ mp: 8, percent: 70, seconds: 30 })
  })

  test('counts one blow before a hit step and leaves the chance alone for a critical', () => {
    expect(skillNumbersAt(provoke, [0, 0, 0, 0, 0])).toEqual({
      mp: 19,
      percent: 70,
      seconds: 30,
      hits: 2,
    })
    expect(skillNumbersAt(provoke, [0, 0, 0, 0, 1])).toEqual({ mp: 15, percent: 70, seconds: 30 })
  })
})

describe('traitExtras', () => {
  const skill: Pick<WikiSkill, 'levels'> = {
    levels: [
      [{ trait: 'unlock', numbers: { power: 5 } }],
      [{ trait: 'damage', numbers: { power: 5 } }],
      [
        { trait: 'target', numbers: { mp: 5 } },
        { trait: 'critical', numbers: { percent: 10 } },
      ],
      [{ trait: 'damage', numbers: { power: 5 } }],
      [
        { trait: 'more_target', numbers: { mp: 10 } },
        { trait: 'more_critical', numbers: { percent: 20 } },
      ],
    ],
  }

  test('sums the targets and the critical chance the choices add', () => {
    expect(traitExtras(skill, [0, 0, 0, 0, 0])).toEqual({ targets: 3 })
    expect(traitExtras(skill, [0, 0, 1, 0, 1])).toEqual({ critical: 30 })
    expect(traitExtras(skill, [0])).toEqual({})
  })
})
