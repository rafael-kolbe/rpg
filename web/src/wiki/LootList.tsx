import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiLoot } from '../protocol/generated/WikiLoot.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ListFilter } from './ListFilter.tsx'
import { droppersOf } from './loot.ts'
import { matchesQuery } from './match-query.ts'
import { RarityName } from './RarityName.tsx'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'
import { MonsterName } from './MonsterName.tsx'

/** Everything only worth selling: what a shop pays and who leaves it. */
export function LootList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const rows = wiki.loot.filter((l) => matchesQuery(query, l.id, t(`loot-${l.id}`)))
  return (
    <>
      <h1>{t('ui-wiki-section-loot')}</h1>
      <p className="wk-muted">{t('ui-wiki-loot-about')}</p>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
      </div>
      <SortableTable<WikiLoot>
        rows={rows}
        rowKey={(l) => l.id}
        rowTestId={(l) => `wiki-loot-${l.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (l) => t(`loot-${l.id}`),
            render: (l) => <RarityName name={t(`loot-${l.id}`)} rarity={l.rarity} />,
          },
          {
            key: 'price',
            label: t('ui-wiki-col-sells-for'),
            sortBy: (l) => l.price,
            numeric: true,
            render: (l) => t('ui-kalds', { amount: l.price }),
          },
          {
            key: 'droppers',
            label: t('ui-wiki-dropped-by'),
            render: (l) =>
              droppersOf(wiki.monsters, 'loot', l.id).map((d, index) => (
                <span key={d.monster.id}>
                  {index > 0 && ', '}
                  <a href={wikiHref(whole, 'monsters', d.monster.id)}>
                    <MonsterName monster={d.monster} />
                  </a>
                </span>
              )),
          },
        ]}
      />
    </>
  )
}
