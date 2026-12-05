import type { I18nContextValue } from '../i18n/i18n-context.ts'
import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'

/**
 * A blow's damage in a table cell: its range (×blows), or what the target
 * does instead (immune, drinks it in).
 */
export function damageText(t: I18nContextValue['t'], steps: BlowSteps): string {
  if (steps.immune) return t('ui-popup-immune')
  if (steps.absorbs) return t('ui-calc-absorbs', { percent: steps.elementPercent })
  const range = t('ui-calc-range', { min: steps.min, max: steps.max })
  return steps.hits > 1 ? `${range} ×${steps.hits}` : range
}

/** A critical's (or an echo's) chance in a table cell. */
export function extraText(steps: BlowSteps): string {
  return steps.extra === null ? '—' : `${steps.extra.percent}%`
}
