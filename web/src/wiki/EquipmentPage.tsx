import type { ReactNode } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { BonusList } from '../game/menu/BonusList.tsx'
import { DroppedBy } from './DroppedBy.tsx'
import { classesText } from './classes-text.ts'
import { InfoTable } from './InfoTable.tsx'
import { droppersOf } from './loot.ts'
import { priceFields } from './price-text.ts'
import { wikiHref } from './wiki-route.ts'
import { statValue } from '../game/menu/stat-text.ts'

/** A weapon's first numbers, in the grid's order. */
const WEAPON_STATS = ['attack', 'magicAttack', 'accuracy']

/**
 * A piece of equipment's entry: who can use it, level, slot and kind,
 * rarity, what shops ask and pay, its numbers, its effects and set, who
 * drops it.
 */
export function EquipmentPage({ id, wiki, whole }: { id: string; wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const piece = wiki.equipment.find((e) => e.id === id)
  if (piece === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const name = t(`equipment-${id}`)
  // An accessory's numbers are what it does (Agility +2), not what it is:
  // they go with its effects.
  const accessory = piece.slot === 'accessory'
  const effects = {
    stats: accessory ? piece.stats : {},
    passives: piece.passives,
    bounties: piece.bounties,
  }
  const sizes = piece.vsSize
  // A weapon's numbers close the grid in a square: Attack and Magic Attack,
  // then Base hit % beside its damage by size; the rest after.
  const first = sizes === null ? [] : WEAPON_STATS
  const stats: [string, ReactNode][] = [
    ...first.map((stat): [string, ReactNode] => [
      t(`ui-wiki-stat-${stat}`),
      statValue(stat, piece.stats[stat] ?? 0),
    ]),
    ...(sizes === null
      ? []
      : [
          [
            t('ui-wiki-sizes'),
            t('ui-wiki-sizes-value', { small: sizes[0], medium: sizes[1], large: sizes[2] }),
          ] as [string, ReactNode],
        ]),
    ...Object.entries(accessory ? {} : piece.stats)
      .filter(([stat]) => !first.includes(stat))
      .map(([stat, value]): [string, ReactNode] => [
        t(`ui-wiki-stat-${stat}`),
        statValue(stat, value),
      ]),
  ]
  const slot = t(`ui-wiki-slot-${piece.slot}`)
  // Six fields before the numbers, so a weapon's close in a square.
  const fields: [string, ReactNode][] = [
    [t('ui-wiki-col-classes'), classesText(t, piece.classes, wiki.classes.length)],
    [t('ui-wiki-col-level'), piece.level],
    [
      t('ui-wiki-col-slot'),
      piece.kind === null ? slot : `${slot} · ${t(`ui-wiki-kind-${piece.kind}`)}`,
    ],
    [t('ui-wiki-col-rarity'), t(`ui-rarity-${piece.rarity}`)],
    ...priceFields(t, piece.prices),
    ...stats,
  ]
  return (
    <article data-testid={`wiki-page-${id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'equipment')}>{t('ui-wiki-section-equipment')}</a> › {name}
      </p>
      <h1 className={`wk-rarity wk-rarity--${piece.rarity}`}>
        {name} <small>({id})</small>
      </h1>
      <InfoTable fields={fields} perRow={2} />
      {Object.keys(effects.stats).length + effects.passives.length + effects.bounties.length >
        0 && (
        <>
          <h2>{t('ui-gear-effects')}</h2>
          <BonusList bonus={effects} />
        </>
      )}
      {piece.set !== null && (
        <>
          <h2>{t('ui-gear-set', { name: t(`set-${piece.set.id}`) })}</h2>
          <ul>
            {piece.set.pieces.map((other) => (
              <li key={other}>
                <a href={wikiHref(whole, 'equipment', other)}>{t(`equipment-${other}`)}</a>
              </li>
            ))}
          </ul>
          <p>{t('ui-gear-set-bonus')}</p>
          <BonusList bonus={piece.set} />
        </>
      )}
      <h2>{t('ui-wiki-dropped-by')}</h2>
      <DroppedBy droppers={droppersOf(wiki.monsters, 'equipment', id)} whole={whole} />
    </article>
  )
}
