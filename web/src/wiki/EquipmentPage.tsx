import type { ReactNode } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { DroppedBy } from './DroppedBy.tsx'
import { InfoTable } from './InfoTable.tsx'
import { droppersOf } from './loot.ts'
import { wikiHref } from './wiki-route.ts'

/**
 * A piece of equipment's entry: level, slot, kind, price, rarity, who can
 * use it, its numbers, who drops it.
 */
export function EquipmentPage({ id, wiki, whole }: { id: string; wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const piece = wiki.equipment.find((e) => e.id === id)
  if (piece === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const name = t(`equipment-${id}`)
  const fields: [string, ReactNode][] = [
    [t('ui-wiki-col-level'), piece.level],
    [t('ui-wiki-col-slot'), t(`ui-wiki-slot-${piece.slot}`)],
    [t('ui-wiki-col-kind'), piece.kind === null ? '—' : t(`ui-wiki-kind-${piece.kind}`)],
    [t('ui-wiki-col-price'), t('ui-kalds', { amount: piece.price })],
    [t('ui-wiki-col-rarity'), t(`ui-rarity-${piece.rarity}`)],
    [t('ui-wiki-col-classes'), piece.classes.map((c) => t(`class-${c}`)).join(', ') || '—'],
    ...Object.entries(piece.stats).map(([stat, value]): [string, ReactNode] => [
      t(`ui-wiki-stat-${stat}`),
      value,
    ]),
  ]
  return (
    <article data-testid={`wiki-page-${id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'equipment')}>{t('ui-wiki-section-equipment')}</a> › {name}
      </p>
      <h1 className={`wk-rarity wk-rarity--${piece.rarity}`}>
        {name} <small>({id})</small>
      </h1>
      <InfoTable fields={fields} perRow={2} />
      <h2>{t('ui-wiki-dropped-by')}</h2>
      <DroppedBy droppers={droppersOf(wiki.monsters, 'equipment', id)} whole={whole} />
    </article>
  )
}
