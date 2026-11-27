import { useEffect, useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { fetchWiki } from '../api/fetch-wiki.ts'
import { LanguageSelect } from '../components/LanguageSelect.tsx'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { TextInput } from '../ui/TextInput.tsx'
import { Window } from '../ui/Window.tsx'
import { ActionEntry } from './ActionEntry.tsx'
import { BattleRules } from './BattleRules.tsx'
import { MonsterPage } from './MonsterPage.tsx'
import { MonsterTable } from './MonsterTable.tsx'
import './wiki.css'

const TABS = ['monsters', 'actions', 'items', 'equipment', 'battle'] as const
type Tab = (typeof TABS)[number]

interface Props {
  /** The author's wiki (`/sandbox/wiki`), every entry; else the player's. */
  whole: boolean
  /** The monster whose page is open (`…/monsters/<id>`), or the lists. */
  monster: string | null
}

/**
 * The game's content as it is loaded right now (monsters, actions, items,
 * equipment) and its battle rules, translated, with a search. `/wiki` shows
 * the logged-in player only what the account has come to know;
 * `/sandbox/wiki` (sandbox builds) shows everything.
 */
export function WikiPage({ whole, monster }: Props) {
  const { t } = useTranslation()
  const [wiki, setWiki] = useState<Wiki | null | 'missing'>(null)
  const [tab, setTab] = useState<Tab>('monsters')
  const [search, setSearch] = useState('')

  useEffect(() => {
    const controller = new AbortController()
    fetchWiki(whole, controller.signal)
      .then((loaded) => setWiki(loaded ?? 'missing'))
      .catch(() => {
        // Aborted on unmount: nothing to update.
      })
    return () => controller.abort()
  }, [whole])

  if (wiki === null) return <main className="wiki">{t('ui-wiki-loading')}</main>
  if (wiki === 'missing') {
    return (
      <main className="wiki">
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

  const base = whole ? '/sandbox/wiki' : '/wiki'
  if (monster !== null) {
    const found = wiki.monsters.find((m) => m.id === monster)
    return (
      <main className="wiki">
        <header className="wiki__header">
          <h1>{t(whole ? 'ui-wiki-title-whole' : 'ui-wiki-title')}</h1>
          <LanguageSelect />
        </header>
        {found ? (
          <MonsterPage monster={found} wiki={wiki} base={base} />
        ) : (
          <p>
            {t('ui-wiki-not-found')} <a href={base}>{t('ui-wiki-back')}</a>
          </p>
        )}
      </main>
    )
  }

  const query = search.trim().toLowerCase()
  const matches = (...texts: string[]) =>
    query === '' || texts.some((text) => text.toLowerCase().includes(query))

  return (
    <main className="wiki">
      <header className="wiki__header">
        <h1>{t(whole ? 'ui-wiki-title-whole' : 'ui-wiki-title')}</h1>
        <LanguageSelect />
      </header>
      {!whole && <p className="wiki__note">{t('ui-wiki-discovered-only')}</p>}
      <div className="wiki__controls">
        {TABS.map((name) => (
          <Button
            key={name}
            onClick={() => setTab(name)}
            pressed={tab === name}
            testId={`wiki-tab-${name}`}
          >
            {t(`ui-wiki-tab-${name}`)}
          </Button>
        ))}
        <TextInput
          label={t('ui-wiki-search')}
          value={search}
          onChange={setSearch}
          testId="wiki-search"
        />
      </div>
      <div className="wiki__entries">
        {tab === 'battle' && <BattleRules wiki={wiki} />}
        {tab === 'monsters' && (
          <MonsterTable
            monsters={wiki.monsters.filter((m) => matches(m.id, t(m.name)))}
            base={base}
          />
        )}
        {tab === 'actions' &&
          wiki.actions
            .filter((a) => matches(a.id, t(`action-${a.id}`)))
            .map((a) => <ActionEntry key={a.id} action={a} />)}
        {tab === 'items' &&
          Object.entries(wiki.items)
            .filter(([id]) => matches(id, t(`item-${id}`)))
            .map(([id, item]) => (
              <Window key={id} className="wiki-entry">
                <h3>
                  <span className={`rarity--${item.rarity}`}>{t(`item-${id}`)}</span>{' '}
                  <small>
                    {t(`ui-rarity-${item.rarity}`)} · {id}
                  </small>
                </h3>
                <p>
                  {t(`action-${item.action}.description`, {
                    ...wiki.actions.find((a) => a.id === item.action)?.numbers,
                  })}
                </p>
              </Window>
            ))}
        {tab === 'equipment' &&
          wiki.equipment
            .filter((e) => matches(e.id, t(`equipment-${e.id}`)))
            .map((e) => (
              <Window key={e.id} className="wiki-entry">
                <h3>
                  <span className={`rarity--${e.rarity}`}>{t(`equipment-${e.id}`)}</span>{' '}
                  <small>
                    {t(`ui-rarity-${e.rarity}`)} · {e.id}
                  </small>
                </h3>
                <p className="wiki-entry__line">
                  {t(`ui-wiki-slot-${e.slot}`)} · {e.classes.map((c) => t(`class-${c}`)).join(', ')}
                </p>
                <dl className="wiki-entry__grid">
                  {Object.entries(e.stats).map(([name, value]) => (
                    <div key={name}>
                      <dt>{t(`ui-wiki-stat-${name}`)}</dt>
                      <dd>{value}</dd>
                    </div>
                  ))}
                </dl>
              </Window>
            ))}
      </div>
    </main>
  )
}
