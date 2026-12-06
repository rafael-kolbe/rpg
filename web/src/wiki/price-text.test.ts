import { describe, expect, test } from 'vitest'

import type { TranslationArgs } from '../i18n/locales.ts'
import { priceFields } from './price-text.ts'

/** Writes the message id and its arguments, to check what is asked for. */
const t = (id: string, args?: TranslationArgs) =>
  args === undefined ? id : `${id}(${Object.values(args).map(String).join(',')})`

describe('priceFields', () => {
  test('shows what the shops ask and what they pay back', () => {
    expect(priceFields(t, { buy: 60, sell: 12 })).toEqual([
      ['ui-wiki-col-buy', 'ui-kalds(60)'],
      ['ui-wiki-col-sell', 'ui-kalds(12)'],
    ])
  })

  test('says a piece no shop sells only drops', () => {
    expect(priceFields(t, { buy: null, sell: 30 })[0]).toEqual([
      'ui-wiki-col-buy',
      'ui-wiki-not-sold',
    ])
  })
})
