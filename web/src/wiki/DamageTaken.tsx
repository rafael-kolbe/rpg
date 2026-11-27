import type { ElementTaken } from '../protocol/generated/ElementTaken.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/** The widest bar: 300% of the plain damage or more fills it. */
const FULL_PERCENT = 300

/**
 * What a plain (Neutral) blow and a level 1 blow of each element do to the
 * monster: a bar per element, in its color, with the share of the damage,
 * Immune or what it absorbs.
 */
export function DamageTaken({ taken }: { taken: ElementTaken[] }) {
  const { t } = useTranslation()
  return (
    <table className="wiki-damage" data-testid="wiki-damage-taken">
      <tbody>
        {taken.map(({ element: kind, taken: what }) => {
          const element = kind ?? 'neutral'
          const percent = what.type === 'immune' ? 0 : what.percent
          const label =
            what.type === 'immune'
              ? t('ui-wiki-damage-immune')
              : what.type === 'absorbs'
                ? t('ui-wiki-damage-absorbs', { percent })
                : `${percent}%`
          return (
            <tr key={element} className={`wiki-damage__row wiki-damage__row--${what.type}`}>
              <th className={`element--${element}`}>{t(`ui-element-${element}`)}</th>
              <td className="wiki-damage__bar">
                <span
                  className={`wiki-damage__fill element--${element}`}
                  style={{ width: `${Math.min(100, (percent * 100) / FULL_PERCENT)}%` }}
                />
              </td>
              <td className="wiki-damage__value">{label}</td>
            </tr>
          )
        })}
      </tbody>
    </table>
  )
}
