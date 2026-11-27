import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { basisPointsAsPercent } from '../utils/percent.ts'
import { dropBandOf } from './rarity.ts'

/**
 * What a monster leaves: money, then each drop (rolled on its own, all may
 * come at once) with how many, its chance and how likely that is; the name
 * in the item's rarity color. Then what it carries for itself.
 */
export function MonsterLoot({ monster }: { monster: WikiMonster }) {
  const { t } = useTranslation()
  const carried = Object.entries(monster.items)
  return (
    <>
      <p className="wiki-entry__line">{t('ui-kalds', { amount: monster.kalds })}</p>
      {monster.loot.length === 0 ? (
        <p className="wiki-entry__line">{t('ui-wiki-no-loot')}</p>
      ) : (
        <table className="wiki-table" data-testid="wiki-loot">
          <thead>
            <tr>
              <th>{t('ui-wiki-loot-item')}</th>
              <th>{t('ui-wiki-loot-count')}</th>
              <th>{t('ui-wiki-loot-chance')}</th>
              <th>{t('ui-wiki-loot-band')}</th>
            </tr>
          </thead>
          <tbody>
            {monster.loot.map((drop) => (
              <tr key={`${drop.kind}-${drop.id}`}>
                <td className={`rarity--${drop.rarity}`}>
                  {t(drop.kind === 'item' ? `item-${drop.id}` : `equipment-${drop.id}`)}{' '}
                  <small>{t(`ui-rarity-${drop.rarity}`)}</small>
                </td>
                <td>{drop.min === drop.max ? drop.min : `${drop.min}–${drop.max}`}</td>
                <td>{basisPointsAsPercent(drop.chance)}</td>
                <td>{t(`ui-wiki-band-${dropBandOf(drop.chance)}`)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {carried.map(([item, count]) => (
        <p key={item} className="wiki-entry__line">
          {t('ui-wiki-carries', { item: t(`item-${item}`), count: count ?? 0 })}
        </p>
      ))}
    </>
  )
}
