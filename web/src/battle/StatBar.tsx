import { Gauge } from '../ui/Gauge.tsx'

interface Props {
  label: string
  value: number
  max: number
  variant: 'hp' | 'mp'
}

/**
 * The bar with its text inside: the label on the left, "312/400" on the
 * right, over a neutral track that shows the whole.
 */
export function StatBar({ label, value, max, variant }: Props) {
  return (
    <span className="stat-bar">
      <Gauge value={value} max={max} variant={variant} />
      <span className="stat-bar__label">{label}</span>
      <span className="stat-bar__value">
        {value}/{max}
      </span>
    </span>
  )
}
