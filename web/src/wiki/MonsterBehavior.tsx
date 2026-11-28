import type { AiRule } from '../protocol/generated/AiRule.ts'
import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { conditionText, targetText } from './behavior-text.ts'
import { wikiHref } from './wiki-route.ts'

interface Props {
  monster: WikiMonster
  wiki: Wiki
  whole: boolean
}

/**
 * A monster's script in words, phase by phase: the rules with a condition
 * in priority order, then the ones drawn by chance when none applies; what
 * each does and to whom.
 */
export function MonsterBehavior({ monster, wiki, whole }: Props) {
  const { t } = useTranslation()
  const phases = monster.script?.phases ?? []
  if (phases.length === 0) return <p className="wk-muted">{t('ui-wiki-no-script')}</p>

  const action = (rule: AiRule) => {
    const id = rule.act.type === 'attack' ? monster.attack : rule.act.id
    const item = rule.act.type === 'item' ? wiki.items[rule.act.id] : undefined
    const actionId = item?.action ?? id
    const name = rule.act.type === 'item' ? t(`item-${id}`) : t(`action-${id}`)
    const href = wikiHref(whole, rule.act.type === 'item' ? 'items' : 'actions', id)
    return { name, href, def: wiki.actions.find((a) => a.id === actionId) }
  }
  // An action that reaches a whole side or the user ignores the rule's target.
  const whom = (rule: AiRule) => {
    const target = action(rule).def?.target
    if (target === undefined || target === 'single_enemy' || target === 'single_ally') {
      return targetText(rule.target, t)
    }
    return t(`ui-wiki-target-${target}`)
  }

  return (
    <>
      <p className="wk-muted">{t('ui-wiki-behavior-note')}</p>
      {phases.map((phase) => {
        const drawn = phase.rules.filter((rule) => rule.when.type === 'always')
        const total = drawn.reduce((sum, rule) => sum + rule.weight, 0)
        return (
          <section key={phase.fromHpPercent} className="wk-phase">
            <h3>
              {phase.fromHpPercent >= 100
                ? t('ui-wiki-phase-start')
                : t('ui-wiki-phase-from', { percent: phase.fromHpPercent })}
            </h3>
            <div className="wk-scroll">
              <table className="wk-table">
                <thead>
                  <tr>
                    <th>{t('ui-wiki-col-when')}</th>
                    <th>{t('ui-wiki-col-does')}</th>
                    <th>{t('ui-wiki-col-target')}</th>
                    <th className="wk-num">{t('ui-wiki-loot-chance')}</th>
                  </tr>
                </thead>
                <tbody>
                  {phase.rules.map((rule, index) => {
                    const { name, href } = action(rule)
                    const when = conditionText(rule.when, t)
                    return (
                      <tr key={index}>
                        <td>{when ?? <em>{t('ui-wiki-when-otherwise')}</em>}</td>
                        <td>
                          <a href={href}>{name}</a>
                        </td>
                        <td>{whom(rule)}</td>
                        <td className="wk-num">
                          {when === null && total > 0
                            ? `${Math.round((rule.weight * 100) / total)}%`
                            : '—'}
                        </td>
                      </tr>
                    )
                  })}
                </tbody>
              </table>
            </div>
          </section>
        )
      })}
    </>
  )
}
