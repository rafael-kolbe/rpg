import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/**
 * A monster's name, with its wiki note in small letters beside it when it
 * has one (two monsters of the same name, told apart only here).
 */
export function MonsterName({ monster }: { monster: Pick<WikiMonster, 'name' | 'tag'> }) {
  const { t } = useTranslation()
  return (
    <>
      {t(monster.name)}
      {monster.tag !== null && <small className="wk-name-note"> ({t(monster.tag)})</small>}
    </>
  )
}
