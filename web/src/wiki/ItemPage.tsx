import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { DroppedBy } from './DroppedBy.tsx'
import { InfoTable } from './InfoTable.tsx'
import { droppersOf } from './loot.ts'
import { priceFields } from './price-text.ts'
import { wikiHref } from './wiki-route.ts'

/** An item's entry: rarity, what shops ask and pay, what it does, and who drops it. */
export function ItemPage({ id, wiki, whole }: { id: string; wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const item = wiki.items[id]
  if (item === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const action = wiki.actions.find((a) => a.id === item.action)
  const name = t(`item-${id}`)
  return (
    <article data-testid={`wiki-page-${id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'items')}>{t('ui-wiki-section-items')}</a> › {name}
      </p>
      <h1 className={`wk-rarity wk-rarity--${item.rarity}`}>
        {name} <small>({id})</small>
      </h1>
      <InfoTable
        perRow={2}
        fields={[
          [t('ui-wiki-col-rarity'), t(`ui-rarity-${item.rarity}`)],
          [
            t('ui-wiki-col-action'),
            <a key="a" href={wikiHref(whole, 'actions', item.action)}>
              {t(`action-${item.action}`)}
            </a>,
          ],
          ...priceFields(t, item.prices),
          [t('ui-wiki-col-effect'), t(`action-${item.action}.description`, action?.numbers ?? {})],
        ]}
      />
      <h2>{t('ui-wiki-dropped-by')}</h2>
      <DroppedBy droppers={droppersOf(wiki.monsters, 'item', id)} whole={whole} />
    </article>
  )
}
