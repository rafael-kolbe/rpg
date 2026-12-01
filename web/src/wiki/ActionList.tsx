import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiAction } from '../protocol/generated/WikiAction.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { abilitiesOf } from './abilities.ts'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'

/** Every technic and spell, with its cost and effect. */
export function ActionList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const rows = abilitiesOf(wiki).filter((a) => matchesQuery(query, a.id, t(`action-${a.id}`)))
  return (
    <>
      <h1>{t('ui-wiki-section-actions')}</h1>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
      </div>
      <SortableTable<WikiAction>
        rows={rows}
        rowKey={(a) => a.id}
        rowTestId={(a) => `wiki-action-${a.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (a) => t(`action-${a.id}`),
            render: (a) => <a href={wikiHref(whole, 'actions', a.id)}>{t(`action-${a.id}`)}</a>,
          },
          {
            key: 'category',
            label: t('ui-wiki-col-category'),
            sortBy: (a) => a.category,
            render: (a) => t(`ui-wiki-category-${a.category}`),
          },
          {
            key: 'mp',
            label: t('ui-stat-mp'),
            sortBy: (a) => a.mpCost,
            numeric: true,
            render: (a) => a.mpCost || '—',
          },
          {
            key: 'target',
            label: t('ui-wiki-col-target'),
            render: (a) => t(`ui-wiki-target-${a.target}`),
          },
          {
            key: 'effect',
            label: t('ui-wiki-col-effect'),
            render: (a) => t(`action-${a.id}.description`, a.numbers),
          },
        ]}
      />
    </>
  )
}
