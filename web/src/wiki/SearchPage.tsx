import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { abilitiesOf } from './abilities.ts'
import { matchesQuery } from './match-query.ts'
import { wikiHref, type WikiSection } from './wiki-route.ts'
import { monsterLabel } from './monster-name.ts'

/** Everything whose name or id matches the search, grouped by section. */
export function SearchPage({ wiki, whole, query }: { wiki: Wiki; whole: boolean; query: string }) {
  const { t } = useTranslation()
  const groups: [WikiSection, [string, string][]][] = [
    ['monsters', wiki.monsters.map((m) => [m.id, monsterLabel(t, m)])],
    ['items', Object.keys(wiki.items).map((id) => [id, t(`item-${id}`)])],
    ['equipment', wiki.equipment.map((e) => [e.id, t(`equipment-${e.id}`)])],
    ['loot', wiki.loot.map((l) => [l.id, t(`loot-${l.id}`)])],
    ['actions', abilitiesOf(wiki).map((a) => [a.id, t(`action-${a.id}`)])],
  ]
  const found = groups
    .map(([section, entries]): [WikiSection, [string, string][]] => [
      section,
      entries.filter(([id, name]) => matchesQuery(query, id, name)),
    ])
    .filter(([, entries]) => entries.length > 0)
  return (
    <article data-testid="wiki-results">
      <h1>{t('ui-wiki-results', { query })}</h1>
      {found.length === 0 && <p className="wk-muted">{t('ui-wiki-none')}</p>}
      {found.map(([section, entries]) => (
        <section key={section}>
          <h2>{t(`ui-wiki-section-${section}`)}</h2>
          <ul className="wk-list">
            {entries.map(([id, name]) => (
              <li key={id}>
                <a href={wikiHref(whole, section, id)}>{name}</a>{' '}
                <small className="wk-muted">({id})</small>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </article>
  )
}
