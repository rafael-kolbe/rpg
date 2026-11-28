import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ElementBadge } from './ElementBadge.tsx'
import { LevelPicker } from './LevelPicker.tsx'
import { TakenCell } from './TakenCell.tsx'

const TIERS = [1, 2, 3] as const
const RULES = ['levels', 'relations', 'undermines', 'tiers', 'same', 'neutral', 'bonuses'] as const

/**
 * The elemental table: every element by tier (what it beats, its pair, its
 * minor weakness, the special ones), the rules, and the whole chart of what
 * each element does to each other one, at the chosen target level.
 */
export function ElementsPage({ wiki }: { wiki: Wiki }) {
  const { t } = useTranslation()
  const [level, setLevel] = useState(1)
  const rows = wiki.chart.find((at) => at.level === level)?.at ?? []
  const name = (element: string) => t(`ui-element-${element}`)
  const underminer = (element: string) =>
    wiki.elements.find((e) => e.undermines === element)?.element
  return (
    <article data-testid="wiki-elements">
      <h1>{t('ui-wiki-section-elements')}</h1>
      <table className="wk-table">
        <thead>
          <tr>
            <th>{t('ui-wiki-col-tier')}</th>
            <th>{t('ui-wiki-col-element')}</th>
            <th>{t('ui-wiki-col-relations')}</th>
          </tr>
        </thead>
        <tbody>
          {TIERS.flatMap((tier) =>
            wiki.elements
              .filter((e) => e.tier === tier)
              .map((e) => (
                <tr key={e.element} data-testid={`wiki-element-${e.element}`}>
                  <td className="wk-num">{tier}</td>
                  <td>
                    <ElementBadge element={e.element} />
                  </td>
                  <td>
                    {[
                      e.beats !== null &&
                        e.beats !== e.element &&
                        t('ui-wiki-beats', { element: name(e.beats) }),
                      e.pair !== null && t('ui-wiki-pair', { element: name(e.pair) }),
                      e.undermines !== null &&
                        t('ui-wiki-undermines', { element: name(e.undermines) }),
                      underminer(e.element) !== undefined &&
                        t('ui-wiki-undermined-by', { element: name(underminer(e.element) ?? '') }),
                      (tier === 3 || e.element === 'ghost') &&
                        t(`ui-wiki-element-about-${e.element}`),
                    ]
                      .filter(Boolean)
                      .join(' · ') || '—'}
                  </td>
                </tr>
              )),
          )}
        </tbody>
      </table>

      <h2>{t('ui-wiki-element-rules')}</h2>
      <ul className="wk-list">
        {RULES.map((rule) => (
          <li key={rule}>{t(`ui-wiki-element-rule-${rule}`)}</li>
        ))}
      </ul>

      <h2>{t('ui-wiki-chart')}</h2>
      <p className="wk-muted">{t('ui-wiki-chart-note')}</p>
      <LevelPicker level={level} onChange={setLevel} />
      <div className="wk-scroll">
        <table className="wk-table wk-chart" data-testid="wiki-chart">
          <thead>
            <tr>
              <th>{t('ui-wiki-chart-corner')}</th>
              {rows[0]?.against.map(({ element }) => (
                <th key={element ?? 'neutral'}>
                  <ElementBadge element={element} />
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.attack ?? 'neutral'}>
                <th>
                  <ElementBadge element={row.attack} />
                </th>
                {row.against.map(({ element, taken }) => (
                  <td key={element ?? 'neutral'}>
                    <TakenCell taken={taken} />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </article>
  )
}
