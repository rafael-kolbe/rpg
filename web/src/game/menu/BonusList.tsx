import type { SetView } from '../../protocol/generated/SetView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { bountyText, passiveText } from './passive-text.ts'
import { statValue } from './stat-text.ts'

/**
 * What a bonus gives, one to a line: its numbers (`Agility +2`,
 * `Critical Chance +3%`, `Spirit -3` for what it takes away), then its
 * passives and what it carves from foes. A piece's, a whole set's, or an
 * accessory's.
 */
export function BonusList({ bonus }: { bonus: Pick<SetView, 'stats' | 'passives' | 'bounties'> }) {
  const { t } = useTranslation()
  return (
    <ul>
      {Object.entries(bonus.stats).map(([stat, value]) => (
        <li key={stat}>
          {t(`ui-wiki-stat-${stat}`)} {value < 0 ? '' : '+'}
          {statValue(stat, value)}
        </li>
      ))}
      {bonus.passives.map((passive, index) => (
        <li key={`p${index}`}>{passiveText(passive, t)}</li>
      ))}
      {bonus.bounties.map((bounty) => (
        <li key={`b${bounty.race}${bounty.item}`}>{bountyText(bounty, t)}</li>
      ))}
    </ul>
  )
}
