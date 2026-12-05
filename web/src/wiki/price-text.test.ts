import { describe, expect, test } from 'vitest'

import type { TranslationArgs } from '../i18n/locales.ts'
import { priceFields } from './price-text.ts'

/** Writes the message id and its arguments, to check what is asked for. */
const t = (id: string, args?: TranslationArgs) =>
  args === undefined ? id : `${id}(${Object.values(args).map(String).join(',')})`

describe('priceFields', () => {
  test('shows one price when every shop asks the same', () => {
    expect(priceFields(t, { buy: { low: 60, high: 60 }, sell: 12 })).toEqual([
      ['ui-wiki-col-buy', 'ui-kalds(60)'],
      ['ui-wiki-col-sell', 'ui-kalds(12)'],
    ])
  })

  test('shows the cheapest to the dearest when shops disagree', () => {
    expect(priceFields(t, { buy: { low: 25, high: 28 }, sell: 5 })[0]).toEqual([
      'ui-wiki-col-buy',
      'ui-wiki-kalds-range(25,28)',
    ])
  })

  test('says a piece no shop sells only drops', () => {
    expect(priceFields(t, { buy: null, sell: 30 })[0]).toEqual([
      'ui-wiki-col-buy',
      'ui-wiki-not-sold',
    ])
  })
})
