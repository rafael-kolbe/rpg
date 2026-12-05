import type { BlowOnMonster } from '../protocol/generated/BlowOnMonster.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { usesToFall } from './blow-math.ts'
import { damageText, extraText } from './blow-text.ts'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'
import { MonsterName } from './MonsterName.tsx'
import { monsterLabel } from './monster-name.ts'

interface Row {
  blow: BlowOnMonster
  monster: WikiMonster
}

/**
 * The blow against every monster the wiki shows: damage, chance to land,
 * critical, and how many uses bring it down.
 */
export function AgainstTable({
  against,
  monsters,
  whole,
}: {
  against: BlowOnMonster[]
  monsters: WikiMonster[]
  whole: boolean
}) {
  const { t } = useTranslation()
  const rows = against.flatMap((blow) => {
    const monster = monsters.find((m) => m.id === blow.monster)
    return monster === undefined ? [] : [{ blow, monster }]
  })
  const uses = (row: Row) => usesToFall(row.blow.hp, row.blow.steps)
  return (
    <SortableTable<Row>
      rows={rows}
      rowKey={(row) => row.monster.id}
      rowTestId={(row) => `calc-against-${row.monster.id}`}
      empty={t('ui-calc-against-none')}
      columns={[
        {
          key: 'monster',
          label: t('ui-wiki-col-monster'),
          sortBy: (row) => monsterLabel(t, row.monster),
          render: (row) => (
            <a href={wikiHref(whole, 'monsters', row.monster.id)}>
              <MonsterName monster={row.monster} />
            </a>
          ),
        },
        {
          key: 'level',
          label: t('ui-wiki-col-level'),
          sortBy: (row) => row.monster.level,
          numeric: true,
          render: (row) => row.monster.level,
        },
        {
          key: 'hp',
          label: t('ui-calc-col-hp'),
          sortBy: (row) => row.blow.hp,
          numeric: true,
          render: (row) => row.blow.hp,
        },
        {
          key: 'damage',
          label: t('ui-calc-damage'),
          sortBy: (row) => row.blow.steps.max,
          numeric: true,
          render: (row) => damageText(t, row.blow.steps),
        },
        {
          key: 'hit',
          label: t('ui-calc-col-hit'),
          sortBy: (row) => row.blow.steps.hitPercent ?? 100,
          numeric: true,
          render: (row) =>
            row.blow.steps.hitPercent === null ? '—' : `${row.blow.steps.hitPercent}%`,
        },
        {
          key: 'critical',
          label: t('ui-calc-col-critical'),
          numeric: true,
          render: (row) => extraText(row.blow.steps),
        },
        {
          key: 'fall',
          label: t('ui-calc-col-to-fall'),
          sortBy: (row) => uses(row) ?? Number.MAX_SAFE_INTEGER,
          numeric: true,
          render: (row) => uses(row) ?? '—',
        },
      ]}
    />
  )
}
