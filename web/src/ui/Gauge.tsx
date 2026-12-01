import { classNames } from '../utils/class-names.ts'
import { percentOf } from '../utils/percent.ts'

interface Props {
  value: number
  max: number
  variant: 'atb' | 'hp' | 'mp' | 'xp' | 'mastery'
  /** Full and actionable (e.g. a ready ATB gauge). */
  highlight?: boolean
}

/** Below this share of the total, an HP bar turns red. */
const LOW_HP_PERCENT = 30

/**
 * A thin horizontal bar; width changes animate between server ticks. An HP
 * bar turns red below 30% of the total.
 */
export function Gauge({ value, max, variant, highlight = false }: Props) {
  const percent = percentOf(value, max)
  return (
    <span
      className={classNames(
        'gauge',
        `gauge--${variant}`,
        variant === 'hp' && percent < LOW_HP_PERCENT && 'gauge--low',
        highlight && 'gauge--highlight',
      )}
    >
      <span style={{ width: `${percent}%` }} />
    </span>
  )
}
