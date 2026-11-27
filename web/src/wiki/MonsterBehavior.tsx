import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { scriptPhases } from './raw-text.ts'

/** A monster's script, phase by phase: when it does what. */
export function MonsterBehavior({ monster, wiki }: { monster: WikiMonster; wiki: Wiki }) {
  const { t } = useTranslation()
  const nameOf = (id: string) => {
    if (id === 'attack') return t(`action-${monster.attack}`)
    return id in wiki.items ? t(`item-${id}`) : t(`action-${id}`)
  }
  const phases = scriptPhases(monster.ai)
  if (phases.length === 0) return <p className="wiki-entry__line">{t('ui-wiki-no-script')}</p>
  return (
    <>
      {phases.map((phase) => (
        <details key={phase.fromHpPercent} className="wiki-entry__script" open>
          <summary>{t('ui-wiki-phase', { percent: phase.fromHpPercent })}</summary>
          <ol>
            {phase.rules.map((rule, index) => (
              <li key={index}>
                {rule.when === '' ? (
                  t('ui-wiki-rule-weight', { weight: rule.weight })
                ) : (
                  <code>{rule.when}</code>
                )}{' '}
                → {nameOf(rule.act)}
              </li>
            ))}
          </ol>
        </details>
      ))}
    </>
  )
}
