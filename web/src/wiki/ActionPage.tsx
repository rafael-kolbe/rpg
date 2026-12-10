import type { Wiki } from '../protocol/generated/Wiki.ts'
import { powerOf } from '../battle/commands.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { StatLines } from '../ui/StatLines.tsx'
import { InfoTable } from './InfoTable.tsx'
import { rawText } from './raw-text.ts'
import { wikiHref } from './wiki-route.ts'
import { MonsterName } from './MonsterName.tsx'

/** An action's entry: what it does, its numbers, and who uses it. */
export function ActionPage({ id, wiki, whole }: { id: string; wiki: Wiki; whole: boolean }) {
  const { t, lines } = useTranslation()
  const action = wiki.actions.find((a) => a.id === id)
  if (action === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const name = t(`action-${id}`)
  const items = Object.entries(wiki.items).filter(([, item]) => item.action === id)
  const users = wiki.monsters.filter((m) => action.knownBy.includes(m.id))
  return (
    <article data-testid={`wiki-page-${id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'actions')}>{t('ui-wiki-section-actions')}</a> › {name}
      </p>
      <h1>
        {name} <small>({id})</small>
      </h1>
      <p>{t(`action-${id}.description`, action.numbers)}</p>
      <StatLines lines={lines(`action-${id}.stats`, action.numbers)} />
      <InfoTable
        fields={[
          [t('ui-wiki-col-category'), t(`ui-wiki-category-${action.category}`)],
          [
            t('ui-wiki-col-target'),
            `${t(`ui-wiki-target-${action.target}`)}${action.hits > 1 ? ` ×${action.hits}` : ''}`,
          ],
          [t('ui-stat-mp'), action.mpCost || '—'],
          [t('ui-wiki-col-power'), powerOf(t, action.numbers) ?? '—'],
          [t('ui-wiki-melee'), t(action.melee ? 'ui-wiki-yes' : 'ui-wiki-no')],
          [
            t('ui-wiki-col-secondary'),
            action.secondary === null
              ? '—'
              : t('ui-wiki-secondary', {
                  attribute: t(`ui-wiki-stat-${action.secondary.attribute}`),
                  boosts: t(`ui-wiki-boosts-${action.secondary.boosts}`),
                }),
          ],
          [
            t('ui-wiki-col-data'),
            <code key="d">
              {rawText(action.effect)}
              {action.also !== null && ` + ${rawText(action.also)}`}
            </code>,
          ],
        ]}
      />
      {users.length > 0 && (
        <>
          <h2>{t('ui-wiki-known-by')}</h2>
          <ul className="wk-list">
            {users.map((m) => (
              <li key={m.id}>
                <a href={wikiHref(whole, 'monsters', m.id)}>
                  <MonsterName monster={m} />
                </a>
              </li>
            ))}
          </ul>
        </>
      )}
      {items.length > 0 && (
        <>
          <h2>{t('ui-wiki-used-by-items')}</h2>
          <ul className="wk-list">
            {items.map(([item]) => (
              <li key={item}>
                <a href={wikiHref(whole, 'items', item)}>{t(`item-${item}`)}</a>
              </li>
            ))}
          </ul>
        </>
      )}
    </article>
  )
}
