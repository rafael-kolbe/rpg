import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { abilitiesOf } from './abilities.ts'
import { ActionTable } from './ActionTable.tsx'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'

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
      <ActionTable rows={rows} whole={whole} />
    </>
  )
}
