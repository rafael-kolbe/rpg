import type { Passive } from '../../protocol/generated/Passive.ts'
import type { SetView } from '../../protocol/generated/SetView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { passiveText } from './passive-text.ts'

/**
 * What a piece does beyond its numbers: its passives, and the set it belongs
 * to with what the whole set gives.
 */
export function GearEffects({ passives, set }: { passives: Passive[]; set: SetView | null }) {
  const { t } = useTranslation()
  if (passives.length === 0 && set === null) return null
  return (
    <div className="gear-effects" data-testid="gear-effects">
      {passives.length > 0 && (
        <>
          <p className="menu-screen__hint">{t('ui-gear-effects')}</p>
          <ul>
            {passives.map((passive, index) => (
              <li key={index}>{passiveText(passive, t)}</li>
            ))}
          </ul>
        </>
      )}
      {set !== null && (
        <>
          <p className="menu-screen__hint">{t('ui-gear-set', { name: t(`set-${set.id}`) })}</p>
          <p>{set.pieces.map((piece) => t(`equipment-${piece}`)).join(' · ')}</p>
          <p className="menu-screen__hint">{t('ui-gear-set-bonus')}</p>
          <ul>
            {Object.entries(set.stats).map(([stat, value]) => (
              <li key={stat}>
                {t(`ui-wiki-stat-${stat}`)} +{value}
              </li>
            ))}
            {set.passives.map((passive, index) => (
              <li key={`p${index}`}>{passiveText(passive, t)}</li>
            ))}
          </ul>
        </>
      )}
    </div>
  )
}
