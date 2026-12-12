import type { Condition } from '../protocol/generated/Condition.ts'
import type { TargetPick } from '../protocol/generated/TargetPick.ts'

/** Translates a Fluent message id with its arguments. */
type Translate = (id: string, args?: Record<string, string | number>) => string

/**
 * When a monster script rule applies, in words: "Below 30% HP", "Alone and
 * every 4–6 actions". `null` for a rule drawn by weight (`always`).
 *
 * @example
 * conditionText({ type: 'user_hp_below', percent: 30 }, t) // → 'Below 30% HP'
 */
export function conditionText(condition: Condition, t: Translate): string | null {
  const status = (kind: string) => t(`ui-status-${kind}`)
  switch (condition.type) {
    case 'always':
      return null
    case 'all_of':
      return condition.conditions
        .map((inner) => conditionText(inner, t))
        .filter((text) => text !== null)
        .join(` ${t('ui-wiki-when-and')} `)
    case 'used_fewer_than':
      return condition.times === 1
        ? t('ui-wiki-when-used_once')
        : t('ui-wiki-when-used_fewer_than', { times: condition.times })
    case 'opponent_has_status':
    case 'user_lacks_status':
    case 'user_has_status':
      return t(`ui-wiki-when-${condition.type}`, { status: status(condition.status) })
    case 'lacks_status_for':
      return t('ui-wiki-when-lacks_status_for', {
        status: status(condition.status),
        actions: condition.actions,
      })
    case 'ally_named_fell':
    case 'allies_named_all_down':
      return t(`ui-wiki-when-${condition.type}`, { name: t(condition.name) })
    case 'user_hp_below':
    case 'ally_hp_below':
    case 'opening':
      return t(`ui-wiki-when-${condition.type}`, { percent: condition.percent })
    case 'every_few_actions':
      return condition.min === condition.max
        ? t('ui-wiki-when-every_n_actions', { actions: condition.min })
        : t('ui-wiki-when-every_few_actions', { min: condition.min, max: condition.max })
    case 'ally_knocked_out':
    case 'alone':
    case 'escape_turned_down':
    case 'holds_loot':
      return t(`ui-wiki-when-${condition.type}`)
  }
}

/**
 * Whom a rule aims at, in words: "Random foe", "Itself".
 *
 * @example
 * targetText({ type: 'lowest_hp_opponent' }, t) // → 'The most hurt foe'
 */
export function targetText(pick: TargetPick, t: Translate): string {
  switch (pick.type) {
    case 'opponent_with_status':
      return t('ui-wiki-pick-opponent_with_status', { status: t(`ui-status-${pick.status}`) })
    case 'ally_named':
    case 'knocked_out_ally_named':
      return t(`ui-wiki-pick-${pick.type}`, { name: t(pick.name) })
    default:
      return t(`ui-wiki-pick-${pick.type}`)
  }
}
