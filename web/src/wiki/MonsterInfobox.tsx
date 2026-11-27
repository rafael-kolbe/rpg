import type { ReactNode } from 'react'

import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { initialsOf } from '../utils/initials.ts'
import { ElementTag } from './ElementTag.tsx'

/** The box beside a monster's page: its face and its numbers at a glance. */
export function MonsterInfobox({ monster }: { monster: WikiMonster }) {
  const { t } = useTranslation()
  const name = t(monster.name)
  const rows: [string, ReactNode][] = [
    [t('ui-wiki-col-level'), monster.level],
    [t('ui-wiki-col-rank'), t(`ui-rank-${monster.rank}`)],
    [t('ui-stat-hp'), monster.maxHp],
    [t('ui-stat-mp'), monster.maxMp],
    [t('ui-wiki-col-xp'), monster.xp],
    [t('ui-wiki-col-kalds'), monster.kalds],
    [t('ui-wiki-col-element'), <ElementTag key="element" element={monster.element} />],
    ...Object.entries({ ...monster.attributes, ...monster.equipment }).map(
      ([stat, value]): [string, ReactNode] => [t(`ui-wiki-stat-${stat}`), value],
    ),
  ]
  return (
    <aside className="wiki-infobox" data-testid="wiki-infobox">
      <h3>{name}</h3>
      <div className="wiki-infobox__face" aria-hidden="true">
        {initialsOf(name)}
      </div>
      <dl>
        {rows.map(([label, value]) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </aside>
  )
}
