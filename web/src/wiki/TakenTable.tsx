import type { TakenBlow } from '../protocol/generated/TakenBlow.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { usesToFall } from './blow-math.ts'
import { damageText, extraText } from './blow-text.ts'
import { SortableTable } from './SortableTable.tsx'

/** What each of the monster's attacks does to the hero, and how many it takes to bring it down. */
export function TakenTable({ taken, hp }: { taken: TakenBlow[]; hp: number }) {
  const { t } = useTranslation()
  return (
    <SortableTable<TakenBlow>
      rows={taken}
      rowKey={(row) => row.action}
      rowTestId={(row) => `calc-taken-${row.action}`}
      empty={t('ui-calc-taken-none')}
      columns={[
        {
          key: 'action',
          label: t('ui-wiki-col-action'),
          sortBy: (row) => t(`action-${row.action}`),
          render: (row) => t(`action-${row.action}`),
        },
        {
          key: 'damage',
          label: t('ui-calc-damage'),
          sortBy: (row) => row.steps.max,
          numeric: true,
          render: (row) => damageText(t, row.steps),
        },
        {
          key: 'hit',
          label: t('ui-calc-col-hit'),
          numeric: true,
          render: (row) => (row.steps.hitPercent === null ? '—' : `${row.steps.hitPercent}%`),
        },
        {
          key: 'critical',
          label: t('ui-calc-col-critical'),
          numeric: true,
          render: (row) => extraText(row.steps),
        },
        {
          key: 'fall',
          label: t('ui-calc-col-to-fall'),
          sortBy: (row) => usesToFall(hp, row.steps) ?? Number.MAX_SAFE_INTEGER,
          numeric: true,
          render: (row) => {
            const uses = usesToFall(hp, row.steps)
            return uses === null ? '—' : uses
          },
        },
      ]}
    />
  )
}
