import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiItem } from '../protocol/generated/WikiItem.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'
import { RarityName } from './RarityName.tsx'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'

type Row = WikiItem & { id: string }

/** Every item: name in its rarity color, rarity and what it does. */
export function ItemList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const rows: Row[] = Object.entries(wiki.items)
    .flatMap(([id, item]) => (item ? [{ ...item, id }] : []))
    .filter((item) => matchesQuery(query, item.id, t(`item-${item.id}`)))
  const numbers = (action: string) => wiki.actions.find((a) => a.id === action)?.numbers ?? {}
  return (
    <>
      <h1>{t('ui-wiki-section-items')}</h1>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
      </div>
      <SortableTable<Row>
        rows={rows}
        rowKey={(item) => item.id}
        rowTestId={(item) => `wiki-item-${item.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (item) => t(`item-${item.id}`),
            render: (item) => (
              <RarityName
                name={t(`item-${item.id}`)}
                rarity={item.rarity}
                href={wikiHref(whole, 'items', item.id)}
              />
            ),
          },
          {
            key: 'rarity',
            label: t('ui-wiki-col-rarity'),
            sortBy: (item) => item.rarity,
            render: (item) => t(`ui-rarity-${item.rarity}`),
          },
          {
            key: 'effect',
            label: t('ui-wiki-col-effect'),
            render: (item) => t(`action-${item.action}.description`, numbers(item.action)),
          },
        ]}
      />
    </>
  )
}
