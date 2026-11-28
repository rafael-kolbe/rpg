import { countText, type Dropper } from './loot.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { basisPointsAsPercent } from '../utils/percent.ts'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'

/** Who drops an item or a piece of equipment: monster, level, amount, chance. */
export function DroppedBy({ droppers, whole }: { droppers: Dropper[]; whole: boolean }) {
  const { t } = useTranslation()
  return (
    <SortableTable<Dropper>
      rows={droppers}
      rowKey={(d) => `${d.monster.id}-${d.drop.chance}`}
      empty={t('ui-wiki-dropped-by-none')}
      columns={[
        {
          key: 'monster',
          label: t('ui-wiki-col-monster'),
          sortBy: (d) => t(d.monster.name),
          render: (d) => (
            <a href={wikiHref(whole, 'monsters', d.monster.id)}>{t(d.monster.name)}</a>
          ),
        },
        {
          key: 'level',
          label: t('ui-wiki-col-level'),
          sortBy: (d) => d.monster.level,
          numeric: true,
          render: (d) => d.monster.level,
        },
        {
          key: 'count',
          label: t('ui-wiki-loot-count'),
          numeric: true,
          render: (d) => countText(d.drop.min, d.drop.max),
        },
        {
          key: 'chance',
          label: t('ui-wiki-loot-chance'),
          sortBy: (d) => d.drop.chance,
          numeric: true,
          render: (d) => basisPointsAsPercent(d.drop.chance),
        },
      ]}
    />
  )
}
