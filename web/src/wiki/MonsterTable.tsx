import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { ElementTag } from './ElementTag.tsx'

interface Props {
  monsters: WikiMonster[]
  /** Where the wiki lives (`/wiki` or `/sandbox/wiki`); pages hang under it. */
  base: string
}

/** Every monster in a row: name, level, rank, HP, XP and element; a name opens its page. */
export function MonsterTable({ monsters, base }: Props) {
  const { t } = useTranslation()
  return (
    <table className="wiki-table">
      <thead>
        <tr>
          <th>{t('ui-wiki-col-name')}</th>
          <th>{t('ui-wiki-col-level')}</th>
          <th>{t('ui-wiki-col-rank')}</th>
          <th>{t('ui-stat-hp')}</th>
          <th>{t('ui-wiki-col-xp')}</th>
          <th>{t('ui-wiki-col-element')}</th>
        </tr>
      </thead>
      <tbody>
        {monsters.map((monster) => (
          <tr key={monster.id} data-testid={`wiki-monster-${monster.id}`}>
            <td>
              <a href={`${base}/monsters/${monster.id}`}>{t(monster.name)}</a>
              {monster.boss && <span className="wiki-entry__tag">{t('ui-wiki-boss')}</span>}
            </td>
            <td>{monster.level}</td>
            <td>{t(`ui-rank-${monster.rank}`)}</td>
            <td>{monster.maxHp}</td>
            <td>{monster.xp}</td>
            <td>
              <ElementTag element={monster.element} />
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
