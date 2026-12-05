import type { TranslationArgs } from '../i18n/locales.ts'
import type { WikiPrices } from '../protocol/generated/WikiPrices.ts'

type Translate = (id: string, args?: TranslationArgs) => string

/**
 * An entry's buy and sell fields: what the shops ask (one price, or the
 * cheapest to the dearest when they disagree; a note when only monsters
 * leave it) and what a shop pays.
 */
export function priceFields(t: Translate, prices: WikiPrices): [string, string][] {
  const { buy } = prices
  const asked =
    buy === null
      ? t('ui-wiki-not-sold')
      : buy.low === buy.high
        ? t('ui-kalds', { amount: buy.low })
        : t('ui-wiki-kalds-range', { low: buy.low, high: buy.high })
  return [
    [t('ui-wiki-col-buy'), asked],
    [t('ui-wiki-col-sell'), t('ui-kalds', { amount: prices.sell })],
  ]
}
