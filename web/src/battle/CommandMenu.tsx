import { useState } from 'react'

import type { ActionId } from '../protocol/generated/ActionId.ts'
import type { ActionInfo } from '../protocol/generated/ActionInfo.ts'
import type { BattleState } from '../protocol/generated/BattleState.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'
import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import type { CommandKind } from '../protocol/generated/CommandKind.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { MenuList, type MenuEntry } from '../ui/MenuList.tsx'
import { Window } from '../ui/Window.tsx'
import { rememberedEntry, type RememberedCommand } from './action-memory.ts'
import { describeAction, powerOf, usableAction } from './commands.ts'
import { CommandHelp, type Help } from './CommandHelp.tsx'
import { intentMessage } from './intents.ts'
import { menuOrder } from './menu-grid.ts'

/** Where the player is in the command menu. */
export type MenuLevel = 'root' | 'magic' | 'technic' | 'item'

/** Cells per row of the spell, technic and item grids. */
const GRID_COLUMNS = 3

/** A command waiting for its target. */
export interface PendingCommand {
  kind: CommandKind
  action: ActionInfo
  /** The action it runs, to describe it. */
  id: ActionId
}

interface Props {
  /** The hero choosing; `null` when none needs a command. */
  actor: CombatantState | null
  /** The hero whose command the cancel key is about to take back. */
  withdrawing: CombatantState | null
  state: BattleState
  catalog: Catalog
  level: MenuLevel
  pending: PendingCommand | null
  /** Whether keys reach the menu (not while a line said in battle waits). */
  listening: boolean
  /** Action memory: where the cursor starts. */
  remembered: RememberedCommand | null
  onLevel: (level: MenuLevel) => void
  onChoose: (kind: CommandKind, action: ActionInfo | null) => void
  onCancel: () => void
}

/** A menu entry with what the Description window says about it. */
type Entry = MenuEntry & { help: Help }

/**
 * The bottom panel: the Action window (the choosing hero's name, then the
 * commands, spells, technics or items as a grid) and the Description window
 * (what the entry under the cursor does, and its MP cost or how many are
 * left). The keyboard drives it except while a target is chosen or a
 * command is being withdrawn.
 */
export function CommandMenu(props: Props) {
  const { t, lines } = useTranslation()
  const { actor, withdrawing, pending, level, remembered, catalog, onCancel, onLevel, listening } =
    props
  const [focused, setFocused] = useState<string | null>(null)

  if (withdrawing !== null && withdrawing.intent !== null) {
    const { command } = withdrawing.intent
    const action = command.type === 'item' ? catalog.items[command.id]?.action : command.id
    return (
      <>
        <Window className="command-menu" testId="command-menu">
          <p className="command-menu__title">{t(withdrawing.name)}</p>
          <p data-testid="withdraw-prompt">
            {t('ui-command-withdraw', { action: t(intentMessage(withdrawing.intent)) })}
          </p>
        </Window>
        <CommandHelp help={{ text: action && describeAction(t, catalog, action) }} />
      </>
    )
  }

  if (actor === null) {
    return (
      <>
        <Window className="command-menu command-menu--idle" testId="command-menu">
          {t('ui-command-waiting')}
        </Window>
        <CommandHelp help={{}} />
      </>
    )
  }

  if (pending !== null) {
    return (
      <>
        <Window className="command-menu" testId="command-menu">
          <p className="command-menu__title">{t(actor.name)}</p>
          <p>{t('ui-command-choose-target')}</p>
          <Button onClick={onCancel}>{t('ui-command-back')}</Button>
        </Window>
        <CommandHelp help={{ text: describeAction(t, catalog, pending.id) }} />
      </>
    )
  }

  const entries =
    level === 'root'
      ? rootEntries(props, actor, t)
      : level === 'item'
        ? itemEntries(props, actor, t)
        : actionEntries(props, actor, level, t, lines)
  const columns = level === 'root' ? 1 : GRID_COLUMNS
  const help = entries.find((entry) => entry?.key === focused)?.help ?? {}

  return (
    <>
      <Window className="command-menu" testId="command-menu">
        <p className="command-menu__title">
          {t(actor.name)}
          {level !== 'root' && (
            <Button onClick={() => onLevel('root')}>{t('ui-command-back')}</Button>
          )}
        </p>
        <MenuList
          key={`${actor.id}-${level}`}
          entries={entries}
          columns={columns}
          keyboard={listening}
          onCancel={level === 'root' ? undefined : () => onLevel('root')}
          initialKey={rememberedEntry(remembered, level, catalog)}
          onCursor={setFocused}
          testId={`command-${level}`}
        />
      </Window>
      <CommandHelp help={help} />
    </>
  )
}

type Translate = ReturnType<typeof useTranslation>['t']
type Lines = ReturnType<typeof useTranslation>['lines']

function rootEntries(props: Props, actor: CombatantState, t: Translate): Entry[] {
  const { catalog, onChoose, onLevel } = props
  const attack = catalog.actions[actor.attack]
  const knows = (category: ActionInfo['category']) =>
    actor.actions.some((id) => catalog.actions[id]?.category === category)

  const entries: Entry[] = [
    {
      key: 'attack',
      label: t('ui-command-attack'),
      disabled: !attack,
      onSelect: () => attack && onChoose({ type: 'attack' }, attack),
      help: { text: describeAction(t, catalog, actor.attack) },
    },
  ]
  for (const menu of ['magic', 'technic'] as const) {
    if (knows(menu)) {
      entries.push({
        key: menu,
        label: t(`ui-command-${menu}`),
        onSelect: () => onLevel(menu),
        help: { text: t(`ui-command-${menu}.description`) },
      })
    }
  }
  entries.push({
    key: 'item',
    label: t('ui-command-item'),
    onSelect: () => onLevel('item'),
    help: { text: t('ui-command-item.description') },
  })
  return entries
}

function actionEntries(
  { state, catalog, onChoose }: Props,
  actor: CombatantState,
  category: 'magic' | 'technic',
  t: Translate,
  lines: Lines,
): (Entry | null)[] {
  const known = actor.actions.filter((id) => catalog.actions[id]?.category === category)
  return menuOrder(catalog.menu[category], known).map((id: ActionId) => {
    const action = catalog.actions[id]
    if (action === undefined) return null
    const kind: CommandKind = { type: 'action', id }
    return {
      key: id,
      label: t(`action-${id}`),
      disabled: usableAction(kind, actor, state, catalog) === null,
      onSelect: () => onChoose(kind, action),
      help: {
        text: describeAction(t, catalog, id),
        cost:
          action.mpCost === 0
            ? undefined
            : t(action.mpPerTarget ? 'ui-mp-cost-per-target' : 'ui-mp-cost', {
                cost: action.mpCost,
              }),
        power: powerOf(t, action.numbers),
        stats: [
          ...lines(`action-${id}.stats`, action.numbers),
          ...Object.entries(action.modifiers).map(([name, change]) =>
            t(`ui-modifier-${name}`, { value: change > 0 ? `+${change}` : `${change}` }),
          ),
        ],
      },
    }
  })
}

function itemEntries(
  { state, catalog, onChoose }: Props,
  actor: CombatantState,
  t: Translate,
): Entry[] {
  const counts = new Map(state.inventory.map(({ item, count }) => [item, count]))
  const order = menuOrder(catalog.menu.items, [...counts.keys()])
  return order.map((item) => {
    const kind: CommandKind = { type: 'item', id: item }
    const action = usableAction(kind, actor, state, catalog)
    const info = catalog.items[item]
    return {
      key: item,
      label: t(`item-${item}`),
      disabled: action === null,
      onSelect: () => action && onChoose(kind, action),
      help: {
        text: info && describeAction(t, catalog, info.action),
        cost: t('ui-item-count', { count: counts.get(item) ?? 0 }),
      },
    }
  })
}
