import { useEffect, useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { fetchWiki } from '../api/fetch-wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ActionList } from './ActionList.tsx'
import { ActionPage } from './ActionPage.tsx'
import { ClassList } from './ClassList.tsx'
import { ClassPage } from './ClassPage.tsx'
import { DamageCalculator } from './DamageCalculator.tsx'
import { ElementsPage } from './ElementsPage.tsx'
import { EquipmentList } from './EquipmentList.tsx'
import { EquipmentPage } from './EquipmentPage.tsx'
import { InstanceList } from './InstanceList.tsx'
import { InstancePage } from './InstancePage.tsx'
import { ItemList } from './ItemList.tsx'
import { LootList } from './LootList.tsx'
import { ItemPage } from './ItemPage.tsx'
import { MonsterList } from './MonsterList.tsx'
import { MonsterPage } from './MonsterPage.tsx'
import { SearchPage } from './SearchPage.tsx'
import { StatusesPage } from './StatusesPage.tsx'
import { WikiLayout } from './WikiLayout.tsx'
import type { WikiRoute } from './wiki-route.ts'
import './wiki.css'

interface Props {
  route: WikiRoute
  /** The text searched for (`?q=`). */
  query: string
}

/**
 * The game's wiki, a database website: `/wiki` shows the logged-in player
 * only what the account has come to know; `/sandbox/wiki` (sandbox builds)
 * shows everything. Lists of monsters, items, equipment and actions, a page
 * for each, the battle rules, and a search.
 */
export function WikiPage({ route, query }: Props) {
  const { t } = useTranslation()
  const { whole, section, id } = route
  const [wiki, setWiki] = useState<Wiki | null | 'missing'>(null)

  useEffect(() => {
    const controller = new AbortController()
    fetchWiki(whole, controller.signal)
      .then((loaded) => setWiki(loaded ?? 'missing'))
      .catch(() => {
        // Aborted on unmount: nothing to update.
      })
    return () => controller.abort()
  }, [whole])

  if (wiki === null) return <main className="wikisite wk-message">{t('ui-wiki-loading')}</main>
  if (wiki === 'missing') {
    return (
      <main className="wikisite wk-message">
        {whole ? (
          t('ui-wiki-unavailable')
        ) : (
          <a href="/login" data-testid="wiki-login">
            {t('ui-wiki-login')}
          </a>
        )}
      </main>
    )
  }

  const page = () => {
    switch (section) {
      case 'monsters': {
        if (id === null) return <MonsterList wiki={wiki} whole={whole} />
        const monster = wiki.monsters.find((m) => m.id === id)
        return monster ? (
          <MonsterPage monster={monster} wiki={wiki} whole={whole} />
        ) : (
          <p>{t('ui-wiki-not-found')}</p>
        )
      }
      case 'items':
        return id === null ? (
          <ItemList wiki={wiki} whole={whole} />
        ) : (
          <ItemPage id={id} wiki={wiki} whole={whole} />
        )
      case 'equipment':
        return id === null ? (
          <EquipmentList wiki={wiki} whole={whole} />
        ) : (
          <EquipmentPage id={id} wiki={wiki} whole={whole} />
        )
      case 'loot':
        return <LootList wiki={wiki} whole={whole} />
      case 'actions':
        return id === null ? (
          <ActionList wiki={wiki} whole={whole} />
        ) : (
          <ActionPage id={id} wiki={wiki} whole={whole} />
        )
      case 'classes':
        return id === null ? (
          <ClassList wiki={wiki} whole={whole} />
        ) : (
          <ClassPage id={id} wiki={wiki} whole={whole} />
        )
      case 'instances':
        return id === null ? (
          <InstanceList wiki={wiki} whole={whole} />
        ) : (
          <InstancePage id={id} wiki={wiki} whole={whole} />
        )
      case 'elements':
        return <ElementsPage wiki={wiki} />
      case 'statuses':
        return <StatusesPage wiki={wiki} />
      case 'calculator':
        return <DamageCalculator wiki={wiki} whole={whole} />
      case 'search':
        return <SearchPage wiki={wiki} whole={whole} query={query} />
    }
  }

  return (
    <WikiLayout whole={whole} wiki={wiki} section={section} query={query}>
      {page()}
    </WikiLayout>
  )
}
