import type { SetView } from '../../protocol/generated/SetView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { passiveText } from './passive-text.ts'

/** What a whole set gives: its numbers, then its passives. */
export function SetBonus({ set }: { set: SetView }) {
  const { t } = useTranslation()
  return (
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
  )
}
