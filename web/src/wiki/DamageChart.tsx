import { useState } from 'react'

import type { DamagePoint } from '../protocol/generated/DamagePoint.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { averageOf, axisOf, CHART, levelAt, xOf, yOf } from './damage-chart.ts'

interface Props {
  curve: DamagePoint[]
  /** The build's level, marked on the curve. */
  level: number
  /** The build's own damage there (hand-placed attributes may differ). */
  mark: DamagePoint | null
  /** The monster's HP, drawn as a line when it fits. */
  monsterHp: number | null
}

/**
 * Damage × level: the band between the lowest and the highest roll, the
 * average as a line, the chosen build as a dot, the monster's HP as a dashed
 * line. Pointing at the plot reads the numbers of that level.
 */
export function DamageChart({ curve, level, mark, monsterHp }: Props) {
  const { t } = useTranslation()
  const [hovered, setHovered] = useState<number | null>(null)
  const highest = Math.max(1, ...curve.map((p) => p.max), mark?.max ?? 0)
  const { top, ticks } = axisOf(highest)
  const band = [
    ...curve.map((p) => `${xOf(p.level)},${yOf(p.max, top)}`),
    ...curve.toReversed().map((p) => `${xOf(p.level)},${yOf(p.min, top)}`),
  ].join(' ')
  const line = curve.map((p) => `${xOf(p.level)},${yOf(averageOf(p), top)}`).join(' ')
  const shown = curve.find((p) => p.level === (hovered ?? level)) ?? null
  const hpFits = monsterHp !== null && monsterHp <= top
  return (
    <figure className="wk-chart" data-testid="damage-chart">
      <svg
        viewBox={`0 0 ${CHART.width} ${CHART.height}`}
        role="img"
        aria-label={t('ui-calc-chart')}
        onMouseMove={(event) => {
          const box = event.currentTarget.getBoundingClientRect()
          setHovered(levelAt(((event.clientX - box.left) / box.width) * CHART.width))
        }}
        onMouseLeave={() => setHovered(null)}
      >
        {ticks.map((tick) => (
          <g key={tick} className="wk-chart__grid">
            <line
              x1={CHART.left}
              x2={CHART.width - CHART.right}
              y1={yOf(tick, top)}
              y2={yOf(tick, top)}
            />
            <text x={CHART.left - 6} y={yOf(tick, top)} textAnchor="end" dominantBaseline="middle">
              {tick.toLocaleString()}
            </text>
          </g>
        ))}
        {[1, 10, 20, 30, 40, 50, 60, 70, 80, 90, 99].map((at) => (
          <text
            key={at}
            className="wk-chart__tick"
            x={xOf(at)}
            y={CHART.height - CHART.bottom + 16}
            textAnchor="middle"
          >
            {at}
          </text>
        ))}
        <polygon className="wk-chart__band" points={band} />
        <polyline className="wk-chart__line" points={line} />
        {hpFits && (
          <line
            className="wk-chart__hp"
            x1={CHART.left}
            x2={CHART.width - CHART.right}
            y1={yOf(monsterHp, top)}
            y2={yOf(monsterHp, top)}
          />
        )}
        {mark !== null && (
          <circle className="wk-chart__mark" cx={xOf(level)} cy={yOf(averageOf(mark), top)} r={5} />
        )}
        {hovered !== null && (
          <line
            className="wk-chart__cursor"
            x1={xOf(hovered)}
            x2={xOf(hovered)}
            y1={CHART.top}
            y2={CHART.height - CHART.bottom}
          />
        )}
      </svg>
      <figcaption>
        <span className="wk-chart__key wk-chart__key--line">{t('ui-calc-legend-average')}</span>
        <span className="wk-chart__key wk-chart__key--band">{t('ui-calc-legend-range')}</span>
        {monsterHp !== null && (
          <span className="wk-chart__key wk-chart__key--hp">
            {t('ui-calc-legend-hp', { hp: monsterHp })}
          </span>
        )}
        {shown !== null && (
          <span className="wk-chart__readout" data-testid="damage-readout">
            {t('ui-calc-readout', {
              level: shown.level,
              min: shown.min,
              max: shown.max,
              average: averageOf(shown),
            })}
          </span>
        )}
      </figcaption>
    </figure>
  )
}
