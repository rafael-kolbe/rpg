import type { ReactNode } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { LanguageSelect } from '../components/LanguageSelect.tsx'
import { abilitiesOf } from './abilities.ts'
import { BackToTop } from './BackToTop.tsx'
import { useTranslation } from '../i18n/use-translation.ts'
import { wikiHref, type WikiSection } from './wiki-route.ts'

interface Props {
  whole: boolean
  wiki: Wiki
  section: WikiSection
  /** The search box's text. */
  query: string
  children: ReactNode
}

/**
 * The wiki as a website: a top bar (name, search over every entry,
 * language), the sections on the side with how many entries each holds, the
 * page in the middle, and a way back to the top of a long one.
 */
export function WikiLayout({ whole, wiki, section, query, children }: Props) {
  const { t } = useTranslation()
  const counts: [WikiSection, number][] = [
    ['monsters', wiki.monsters.length],
    ['items', Object.keys(wiki.items).length],
    ['equipment', wiki.equipment.length],
    ['loot', wiki.loot.length],
    ['actions', abilitiesOf(wiki).length],
    ['classes', wiki.classes.length],
    ['instances', wiki.instances.length],
  ]
  const rules: WikiSection[] = ['elements', 'statuses', 'calculator']
  const link = (to: WikiSection, label: ReactNode) => (
    <a
      href={wikiHref(whole, to)}
      className={to === section ? 'wk-nav__link wk-nav__link--here' : 'wk-nav__link'}
      data-testid={`wiki-nav-${to}`}
    >
      {label}
    </a>
  )
  return (
    <div className="wikisite">
      <header className="wk-top">
        <a className="wk-top__brand" href={wikiHref(whole, 'monsters')}>
          {t(whole ? 'ui-wiki-title-whole' : 'ui-wiki-title')}
        </a>
        <form
          className="wk-top__search"
          action={wikiHref(whole, 'search')}
          method="get"
          role="search"
        >
          <input
            name="q"
            defaultValue={query}
            placeholder={t('ui-wiki-search')}
            aria-label={t('ui-wiki-search')}
            data-testid="wiki-search"
          />
          <button type="submit">{t('ui-wiki-search-go')}</button>
        </form>
        <LanguageSelect />
      </header>
      <div className="wk-body">
        <nav className="wk-nav" aria-label={t('ui-wiki-sections')}>
          <h2>{t('ui-wiki-database')}</h2>
          {counts.map(([to, count]) => (
            <span key={to}>
              {link(
                to,
                <>
                  {t(`ui-wiki-section-${to}`)} <small>{count}</small>
                </>,
              )}
            </span>
          ))}
          <h2>{t('ui-wiki-rules')}</h2>
          {rules.map((to) => (
            <span key={to}>{link(to, t(`ui-wiki-section-${to}`))}</span>
          ))}
        </nav>
        <main className="wk-main">
          {!whole && <p className="wk-note">{t('ui-wiki-discovered-only')}</p>}
          {children}
        </main>
      </div>
      <BackToTop />
    </div>
  )
}
