import type { ReactNode } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { DropKind } from '../protocol/generated/DropKind.ts'
import type { WikiDrop } from '../protocol/generated/WikiDrop.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import type { WikiAction } from '../protocol/generated/WikiAction.ts'
import { Portrait } from '../avatars/Portrait.tsx'
import { useTranslation } from '../i18n/use-translation.ts'
import { basisPointsAsPercent } from '../utils/percent.ts'
import { countText } from './loot.ts'
import { ActionTable } from './ActionTable.tsx'
import { ElementBadge } from './ElementBadge.tsx'
import { MonsterName } from './MonsterName.tsx'
import { InfoTable } from './InfoTable.tsx'
import { MonsterBehavior } from './MonsterBehavior.tsx'
import { RarityName } from './RarityName.tsx'
import { dropBandOf } from './rarity.ts'
import { SortableTable } from './SortableTable.tsx'
import { TakenCell } from './TakenCell.tsx'
import { type WikiSection, wikiHref } from './wiki-route.ts'
import { statValue } from '../game/menu/stat-text.ts'
import { passiveText } from '../game/menu/passive-text.ts'

interface Props {
  monster: WikiMonster
  wiki: Wiki
  whole: boolean
}

/** The message prefix of a drop's name, by its kind. */
const DROP_NAME: Record<DropKind, string> = {
  item: 'item',
  equipment: 'equipment',
  loot: 'loot',
  quest: 'quest-item',
}

/** The wiki section a drop's page is in (a quest item has none). */
const DROP_PAGE: Record<DropKind, WikiSection | null> = {
  item: 'items',
  equipment: 'equipment',
  loot: 'loot',
  quest: null,
}

/**
 * A monster's entry: its data block (face, level, HP, element, rewards,
 * attributes), what each element does to it, drops, skills, behavior and
 * where it lives.
 */
export function MonsterPage({ monster, wiki, whole }: Props) {
  const { t } = useTranslation()
  const pageOf = (d: WikiDrop) => {
    const section = DROP_PAGE[d.kind]
    return section === null ? undefined : wikiHref(whole, section, d.id)
  }
  const name = t(monster.name)
  const immunities = [
    ...monster.immuneTo.map((category) =>
      t('ui-wiki-shrugs-off', { category: t(`ui-wiki-category-${category}`) }),
    ),
    ...monster.statusImmunities.map((status) => t(`ui-status-${status}`)),
  ]
  const xpPerHp = (monster.xp / Math.max(1, monster.maxHp)).toFixed(2)
  const fields: [string, ReactNode][] = [
    [t('ui-wiki-col-level'), monster.level],
    [t('ui-stat-hp'), monster.maxHp],
    [t('ui-stat-mp'), monster.maxMp],
    [t('ui-wiki-col-rank'), t(`ui-rank-${monster.rank}`)],
    [t('ui-wiki-col-race'), monster.race === null ? '—' : t(`race-${monster.race}`)],
    [t('ui-wiki-col-size'), t(`ui-size-${monster.size}`)],
    [
      t('ui-wiki-col-element'),
      <ElementBadge key="e" element={monster.element.kind} level={monster.element.level} />,
    ],
    [t('ui-wiki-col-category'), t(`ui-foe-${monster.category}`)],
    ...(monster.rare === null
      ? []
      : [
          [
            t('ui-wiki-rare-spawn'),
            t('ui-wiki-rare-spawn-text', {
              place: t(`instance-${monster.rare.instance}`),
              spots: monster.rare.spots.map((spot) => t(spot)).join(', '),
              chance: basisPointsAsPercent(monster.rare.chance),
              low: monster.rare.respawnHours[0],
              high: monster.rare.respawnHours[1],
            }),
          ] as [string, ReactNode],
        ]),
    [t('ui-wiki-col-xp'), monster.xp],
    [t('ui-wiki-col-kalds'), `${monster.kalds.low}–${monster.kalds.high}`],
    [t('ui-wiki-xp-per-hp'), xpPerHp],
    ...Object.entries({ ...monster.attributes, ...monster.equipment }).map(
      ([stat, value]): [string, ReactNode] => [t(`ui-wiki-stat-${stat}`), statValue(stat, value)],
    ),
    [t('ui-wiki-section-immunities'), immunities.length > 0 ? immunities.join(', ') : '—'],
    ...(monster.passives.length === 0
      ? []
      : [
          [
            t('ui-wiki-section-passives'),
            monster.passives.map((passive) => passiveText(passive, t)).join(', '),
          ] as [string, ReactNode],
        ]),
  ]
  const skills = [monster.attack, ...monster.actions]
    .map((id) => wiki.actions.find((a) => a.id === id))
    .filter((a): a is WikiAction => a !== undefined)
  return (
    <article data-testid={`wiki-page-${monster.id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'monsters')}>{t('ui-wiki-section-monsters')}</a> › {name}
      </p>
      <h1>
        <MonsterName monster={monster} /> <small>({monster.id})</small>
      </h1>
      <InfoTable
        fields={fields}
        face={<Portrait nameId={`monster-${monster.id}`} className="wk-portrait" />}
        testId="wiki-infobox"
      />

      <h2>{t('ui-wiki-section-damage')}</h2>
      <p className="wk-muted">{t('ui-wiki-damage-note')}</p>
      <ul className="wk-element-grid" data-testid="wiki-damage-taken">
        {monster.damageTaken.map(({ element, taken }) => (
          <li key={element ?? 'neutral'}>
            <ElementBadge element={element} />
            <TakenCell taken={taken} />
          </li>
        ))}
      </ul>

      <h2>{t('ui-wiki-section-loot')}</h2>
      <p className="wk-muted">
        {t('ui-wiki-kalds-range', { low: monster.kalds.low, high: monster.kalds.high })}
      </p>
      <SortableTable<WikiDrop>
        rows={monster.loot}
        rowKey={(d) => `${d.kind}-${d.id}`}
        empty={t('ui-wiki-no-loot')}
        columns={[
          {
            key: 'item',
            label: t('ui-wiki-loot-item'),
            render: (d) => (
              <RarityName
                name={
                  d.kind === 'quest'
                    ? t('ui-wiki-quest-drop', { name: t(`quest-item-${d.id}`) })
                    : t(`${DROP_NAME[d.kind]}-${d.id}`)
                }
                rarity={d.rarity}
                href={pageOf(d)}
              />
            ),
          },
          {
            key: 'rarity',
            label: t('ui-wiki-col-rarity'),
            render: (d) => t(`ui-rarity-${d.rarity}`),
          },
          {
            key: 'count',
            label: t('ui-wiki-loot-count'),
            numeric: true,
            render: (d) => countText(d.min, d.max),
          },
          {
            key: 'chance',
            label: t('ui-wiki-loot-chance'),
            sortBy: (d) => d.chance,
            numeric: true,
            render: (d) => basisPointsAsPercent(d.chance),
          },
          {
            key: 'band',
            label: t('ui-wiki-loot-band'),
            render: (d) => t(`ui-wiki-band-${dropBandOf(d.chance)}`),
          },
        ]}
      />
      {Object.entries(monster.items).map(([item, count]) => (
        <p key={item} className="wk-muted">
          {t('ui-wiki-carries', { item: t(`item-${item}`), count: count ?? 0 })}
        </p>
      ))}

      <h2>{t('ui-wiki-section-abilities')}</h2>
      <ActionTable rows={skills} whole={whole} />

      <h2>{t('ui-wiki-section-where')}</h2>
      {monster.foundIn.length > 0 ? (
        <ul className="wk-list">
          {monster.foundIn.map((place) => (
            <li key={place}>{t(`instance-${place}`)}</li>
          ))}
        </ul>
      ) : (
        <p className="wk-muted">{t('ui-wiki-nowhere')}</p>
      )}

      <h2>{t('ui-wiki-section-behavior')}</h2>
      <MonsterBehavior monster={monster} wiki={wiki} whole={whole} />
    </article>
  )
}
