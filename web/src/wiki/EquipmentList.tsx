import { useState } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiEquipment } from '../protocol/generated/WikiEquipment.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { EQUIPMENT_TABS, equipmentTabHref, slotTabOf, tabNameId } from './equipment-tabs.ts'
import { classesText } from './classes-text.ts'
import { ListFilter } from './ListFilter.tsx'
import { matchesQuery } from './match-query.ts'
import { RarityName } from './RarityName.tsx'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'
import { statValue } from '../game/menu/stat-text.ts'

/** One of a piece's numbers (attack, defense…), 0 when it has none. */
function stat(e: WikiEquipment, name: string): number {
  return e.stats[name] ?? 0
}

/** Whether `e` shows in the tab of `slot` (`null`: every slot). */
function inTab(e: WikiEquipment, slot: (typeof EQUIPMENT_TABS)[number]): boolean {
  return slot === null || e.slot === slot
}

/** A column of a piece's number: `—` when it has none. */
function statColumn(t: (id: string) => string, name: string) {
  return {
    key: name,
    label: t(`ui-wiki-stat-${name}`),
    sortBy: (e: WikiEquipment) => stat(e, name),
    numeric: true,
    render: (e: WikiEquipment) => (stat(e, name) ? statValue(name, stat(e, name)) : '—'),
  }
}

/**
 * Every piece of equipment, by slot in tabs (weapons, shields, head…; the
 * address keeps the tab: `?slot=head`): level, slot, kind, rarity, who can
 * use it, and the numbers that matter in that slot.
 */
export function EquipmentList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const tab = slotTabOf(window.location.search)
  const rows = wiki.equipment.filter(
    (e) => inTab(e, tab) && matchesQuery(query, e.id, t(`equipment-${e.id}`)),
  )
  const numbers =
    tab === null
      ? ['attack', 'magicAttack', 'defense', 'magicDefense']
      : tab === 'right_hand'
        ? ['attack', 'magicAttack', 'accuracy']
        : ['defense', 'magicDefense']
  const kinded = tab !== 'cape' && tab !== 'accessory'
  return (
    <>
      <h1>{t('ui-wiki-section-equipment')}</h1>
      <nav className="wk-tabs" aria-label={t('ui-wiki-col-slot')}>
        {EQUIPMENT_TABS.map((slot) => (
          <a
            key={slot ?? 'all'}
            href={equipmentTabHref(whole, slot)}
            className={slot === tab ? 'wk-tabs__tab wk-tabs__tab--here' : 'wk-tabs__tab'}
            data-testid={`wiki-equipment-tab-${slot ?? 'all'}`}
          >
            {t(tabNameId(slot))}{' '}
            <small>{wiki.equipment.filter((e) => inTab(e, slot)).length}</small>
          </a>
        ))}
      </nav>
      <div className="wk-tools">
        <ListFilter value={query} onChange={setQuery} />
      </div>
      <SortableTable<WikiEquipment>
        rows={rows}
        rowKey={(e) => e.id}
        rowTestId={(e) => `wiki-equipment-${e.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (e) => t(`equipment-${e.id}`),
            render: (e) => (
              <RarityName
                name={t(`equipment-${e.id}`)}
                rarity={e.rarity}
                href={wikiHref(whole, 'equipment', e.id)}
              />
            ),
          },
          {
            key: 'level',
            label: t('ui-wiki-col-level'),
            sortBy: (e) => e.level,
            numeric: true,
            render: (e) => e.level,
          },
          ...(tab === null
            ? [
                {
                  key: 'slot',
                  label: t('ui-wiki-col-slot'),
                  sortBy: (e: WikiEquipment) => e.slot,
                  render: (e: WikiEquipment) => t(`ui-wiki-slot-${e.slot}`),
                },
              ]
            : []),
          ...(kinded
            ? [
                {
                  key: 'kind',
                  label: t('ui-wiki-col-kind'),
                  sortBy: (e: WikiEquipment) => e.kind ?? '',
                  render: (e: WikiEquipment) =>
                    e.kind === null ? '—' : t(`ui-wiki-kind-${e.kind}`),
                },
              ]
            : []),
          ...numbers.map((name) => statColumn(t, name)),
          {
            key: 'classes',
            label: t('ui-wiki-col-classes'),
            render: (e) => classesText(t, e.classes, wiki.classes.length),
          },
        ]}
      />
    </>
  )
}
