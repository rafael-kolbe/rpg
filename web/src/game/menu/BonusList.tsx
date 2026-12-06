import type { SetView } from '../../protocol/generated/SetView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { passiveText } from './passive-text.ts'
import { statValue } from './stat-text.ts'

/**
 * What a bonus gives, one to a line: its numbers (`Agility +2`,
 * `Critical Chance +3%`), then its
 * passives. A whole set's bonus, or an accessory's.
 */
export function BonusList({ bonus }: { bonus: Pick<SetView, 'stats' | 'passives'> }) {
  const { t } = useTranslation()
  return (
    <ul>
      {Object.entries(bonus.stats).map(([stat, value]) => (
        <li key={stat}>
          {t(`ui-wiki-stat-${stat}`)} +{statValue(stat, value)}
        </li>
      ))}
      {bonus.passives.map((passive, index) => (
        <li key={`p${index}`}>{passiveText(passive, t)}</li>
      ))}
    </ul>
  )
}
