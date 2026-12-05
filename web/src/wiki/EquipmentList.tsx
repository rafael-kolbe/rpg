import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiEquipment } from '../protocol/generated/WikiEquipment.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'
import { RarityName } from './RarityName.tsx'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'

/** One of a piece's numbers (attack, defense…), 0 when it has none. */
function stat(e: WikiEquipment, name: string): number {
  return e.stats[name] ?? 0
}

/**
 * Every piece of equipment: level, slot, kind, rarity, who can use it, its
 * numbers.
 */
export function EquipmentList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const rows = wiki.equipment.filter((e) => matchesQuery(query, e.id, t(`equipment-${e.id}`)))
  return (
    <>
      <h1>{t('ui-wiki-section-equipment')}</h1>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
      </div>
      <SortableTable<WikiEquipment>
        rows={rows}
        rowKey={(e) => e.id}
        rowTestId={(e) => `wiki-equipment-${e.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (e) => t(`equipment-${e.id}`),
            render: (e) => (
              <RarityName
                name={t(`equipment-${e.id}`)}
                rarity={e.rarity}
                href={wikiHref(whole, 'equipment', e.id)}
              />
            ),
          },
          {
            key: 'level',
            label: t('ui-wiki-col-level'),
            sortBy: (e) => e.level,
            numeric: true,
            render: (e) => e.level,
          },
          {
            key: 'slot',
            label: t('ui-wiki-col-slot'),
            sortBy: (e) => e.slot,
            render: (e) => t(`ui-wiki-slot-${e.slot}`),
          },
          {
            key: 'kind',
            label: t('ui-wiki-col-kind'),
            sortBy: (e) => e.kind ?? '',
            render: (e) => (e.kind === null ? '—' : t(`ui-wiki-kind-${e.kind}`)),
          },
          {
            key: 'attack',
            label: t('ui-wiki-stat-attack'),
            sortBy: (e) => stat(e, 'attack'),
            numeric: true,
            render: (e) => stat(e, 'attack') || '—',
          },
          {
            key: 'magicAttack',
            label: t('ui-wiki-stat-magicAttack'),
            sortBy: (e) => stat(e, 'magicAttack'),
            numeric: true,
            render: (e) => stat(e, 'magicAttack') || '—',
          },
          {
            key: 'defense',
            label: t('ui-wiki-stat-defense'),
            sortBy: (e) => stat(e, 'defense'),
            numeric: true,
            render: (e) => stat(e, 'defense') || '—',
          },
          {
            key: 'magicDefense',
            label: t('ui-wiki-stat-magicDefense'),
            sortBy: (e) => stat(e, 'magicDefense'),
            numeric: true,
            render: (e) => stat(e, 'magicDefense') || '—',
          },
          {
            key: 'classes',
            label: t('ui-wiki-col-classes'),
            render: (e) => e.classes.map((c) => t(`class-${c}`)).join(', '),
          },
        ]}
      />
    </>
  )
}
