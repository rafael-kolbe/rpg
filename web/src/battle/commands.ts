import type { ActionId } from '../protocol/generated/ActionId.ts'
import type { ActionInfo } from '../protocol/generated/ActionInfo.ts'
import type { BattleState } from '../protocol/generated/BattleState.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'
import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import type { CommandKind } from '../protocol/generated/CommandKind.ts'
import type { I18nContextValue } from '../i18n/i18n-context.ts'
import { canTarget } from './targeting.ts'

type Translate = I18nContextValue['t']

/**
 * The action `kind` would run for `actor` right now, or `null` when it cannot
 * be used (unknown, not enough MP, silenced, exhausted, item ran out). Only a UI hint:
 * the server checks again.
 */
export function usableAction(
  kind: CommandKind,
  actor: CombatantState,
  state: BattleState,
  catalog: Catalog,
): ActionInfo | null {
  switch (kind.type) {
    case 'attack':
      return catalog.actions[actor.attack] ?? null
    case 'action': {
      const action = catalog.actions[kind.id]
      if (!action || !actor.actions.includes(kind.id)) return null
      if (mpCostOf(action, actor, state) > actor.mp) return null
      const has = (status: string) => actor.statuses.some((s) => s.kind === status)
      if (action.category === 'magic' && has('silence')) return null
      return action.category === 'technic' && has('exhaust') ? null : action
    }
    case 'item': {
      const count = state.inventory.find((entry) => entry.item === kind.id)?.count ?? 0
      const info = catalog.items[kind.id]
      return count > 0 && info ? (catalog.actions[info.action] ?? null) : null
    }
  }
}

/** MP `action` costs `actor` now: once, or once per target it would reach. */
function mpCostOf(action: ActionInfo, actor: CombatantState, state: BattleState): number {
  if (!action.mpPerTarget) return action.mpCost
  const reached = state.combatants.filter((c) => canTarget(action, actor, c)).length
  return action.mpCost * reached
}

/**
 * An action's power, beside its MP: "Power 24", or "Power 24 × 2" for one
 * of several blows; `undefined` when it neither strikes nor heals.
 */
export function powerOf(
  t: Translate,
  numbers: Partial<Record<string, number>>,
): string | undefined {
  const { power, hits = 1 } = numbers
  if (power === undefined || power === 0) return undefined
  return hits > 1 ? t('ui-power-hits', { power, hits }) : t('ui-power', { power })
}

/** The description of action `id`, with its fixed numbers filled in. */
export function describeAction(t: Translate, catalog: Catalog, id: ActionId): string {
  return t(`action-${id}.description`, catalog.actions[id]?.numbers ?? {})
}

/** Whether two commands are the same choice (same kind, same spell or item). */
export function sameCommand(a: CommandKind, b: CommandKind): boolean {
  return a.type === b.type && ('id' in a ? a.id : null) === ('id' in b ? b.id : null)
}

/** The action `kind` runs for `actor` (an item's own action), if known. */
export function actionIdOf(
  kind: CommandKind,
  actor: CombatantState,
  catalog: Catalog,
): ActionId | undefined {
  switch (kind.type) {
    case 'attack':
      return actor.attack
    case 'action':
      return kind.id
    case 'item':
      return catalog.items[kind.id]?.action
  }
}
