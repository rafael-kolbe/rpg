import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ElementBadge } from './ElementBadge.tsx'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'
import { MonsterName } from './MonsterName.tsx'
import { monsterLabel } from './monster-name.ts'

/** Every monster in a sortable table, with a filter by name and by element. */
export function MonsterList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const [element, setElement] = useState('')
  const rows = wiki.monsters.filter(
    (m) =>
      matchesQuery(query, m.id, monsterLabel(t, m)) &&
      (element === '' || (m.element.kind ?? 'neutral') === element),
  )
  const kinds = ['neutral', ...wiki.elements.map((e) => e.element)]
  return (
    <>
      <h1>{t('ui-wiki-section-monsters')}</h1>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
        <select
          value={element}
          onChange={(event) => setElement(event.target.value)}
          aria-label={t('ui-wiki-col-element')}
          data-testid="wiki-element-filter"
        >
          <option value="">{t('ui-wiki-any-element')}</option>
          {kinds.map((kind) => (
            <option key={kind} value={kind}>
              {t(`ui-element-${kind}`)}
            </option>
          ))}
        </select>
      </div>
      <SortableTable<WikiMonster>
        rows={rows}
        rowKey={(m) => m.id}
        rowTestId={(m) => `wiki-monster-${m.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (m) => monsterLabel(t, m),
            render: (m) => (
              <>
                <a href={wikiHref(whole, 'monsters', m.id)}>
                  <MonsterName monster={m} />
                </a>
                {m.category !== 'common' && (
                  <span className="wk-tag">{t(`ui-foe-${m.category}`)}</span>
                )}
              </>
            ),
          },
          {
            key: 'level',
            label: t('ui-wiki-col-level'),
            sortBy: (m) => m.level,
            numeric: true,
            render: (m) => m.level,
          },
          {
            key: 'rank',
            label: t('ui-wiki-col-rank'),
            sortBy: (m) => m.level,
            render: (m) => t(`ui-rank-${m.rank}`),
          },
          {
            key: 'hp',
            label: t('ui-stat-hp'),
            sortBy: (m) => m.maxHp,
            numeric: true,
            render: (m) => m.maxHp,
          },
          {
            key: 'xp',
            label: t('ui-wiki-col-xp'),
            sortBy: (m) => m.xp,
            numeric: true,
            render: (m) => m.xp,
          },
          {
            key: 'element',
            label: t('ui-wiki-col-element'),
            sortBy: (m) => m.element.kind ?? '',
            render: (m) => <ElementBadge element={m.element.kind} level={m.element.level} />,
          },
        ]}
      />
    </>
  )
}
