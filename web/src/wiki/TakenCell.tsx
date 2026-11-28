import type { Taken } from '../protocol/generated/Taken.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/** How much of a blow lands, as a chart cell: more, less, none or healed. */
export function TakenCell({ taken }: { taken: Taken }) {
  const { t } = useTranslation()
  if (taken.type === 'immune')
    return <span className="wk-taken wk-taken--none">{t('ui-wiki-damage-immune')}</span>
  if (taken.type === 'absorbs') {
    return (
      <span className="wk-taken wk-taken--absorbs">
        {t('ui-wiki-damage-absorbs', { percent: taken.percent })}
      </span>
    )
  }
  const tone = taken.percent > 100 ? 'more' : taken.percent < 100 ? 'less' : 'plain'
  return <span className={`wk-taken wk-taken--${tone}`}>{taken.percent}%</span>
}
