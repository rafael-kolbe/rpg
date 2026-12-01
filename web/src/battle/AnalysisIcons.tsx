import type { CSSProperties } from 'react'

import type { Analysis } from '../protocol/generated/Analysis.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ELEMENT_ICONS } from './element-icons.ts'

/** Bars filled for each size: one, two or all three. */
const SIZE_BARS = { small: 1, medium: 2, large: 3 } as const

/**
 * What analyzing a foe revealed, under its avatar: its element on that
 * element's color, the element's level (1–4) in the corner, and its size as
 * three rising bars, filled up to it.
 */
export function AnalysisIcons({ analysis }: { analysis: Analysis }) {
  const { t } = useTranslation()
  const kind = analysis.element ?? 'neutral'
  const Drawing = ELEMENT_ICONS[kind]
  const size = t(`ui-size-${analysis.size}`)
  return (
    <span className="analysis" data-testid="analysis">
      <span
        className="analysis__element"
        style={{ '--element': `var(--element-${kind})` } as CSSProperties}
        title={t('ui-wiki-attunement', {
          element: t(`ui-element-${kind}`),
          level: analysis.elementLevel,
        })}
      >
        <Drawing />
        <span className="analysis__level">{analysis.elementLevel}</span>
      </span>
      <span className="analysis__size" title={t('ui-battle-size', { size })}>
        {[1, 2, 3].map((bar) => (
          <span
            key={bar}
            className={bar <= SIZE_BARS[analysis.size] ? 'analysis__bar--on' : undefined}
          />
        ))}
      </span>
    </span>
  )
}
