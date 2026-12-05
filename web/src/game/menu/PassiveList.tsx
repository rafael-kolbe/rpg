import type { Passive } from '../../protocol/generated/Passive.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { passiveText } from './passive-text.ts'

/** A piece's (or a set's) passives, one to a line. */
export function PassiveList({ passives }: { passives: Passive[] }) {
  const { t } = useTranslation()
  return (
    <ul>
      {passives.map((passive, index) => (
        <li key={index}>{passiveText(passive, t)}</li>
      ))}
    </ul>
  )
}
