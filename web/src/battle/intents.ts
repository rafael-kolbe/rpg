import type { AnnouncedIntent } from '../protocol/generated/AnnouncedIntent.ts'
import type { CombatantId } from '../protocol/generated/CombatantId.ts'
import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import type { Side } from '../protocol/generated/Side.ts'

/** A target line: someone about to act on someone else. */
export interface TargetLine {
  from: CombatantId
  to: CombatantId
  /** Side of the one acting: red for enemies, blue for the party. */
  side: Side
  /** The two aim at each other: both lines bend apart so neither hides the other. */
  curved: boolean
}

/**
 * One line from each charging combatant with an announced action (an enemy's
 * intent, a hero's chosen command) to each combatant it will hit; a
 * whole-side action draws one line per standing combatant there.
 * Self-targeted actions draw none (the label says it).
 */
export function targetLines(combatants: CombatantState[]): TargetLine[] {
  const pairs = combatants.flatMap(({ id, side, intent }) => {
    if (intent === null) return []
    const { target } = intent
    switch (target.type) {
      case 'one':
        return target.target === id ? [] : [{ from: id, to: target.target, side }]
      case 'side':
        return combatants
          .filter((c) => c.side === target.side && c.id !== id && c.hp > 0 && !c.fled)
          .map((c) => ({ from: id, to: c.id, side }))
      case 'user':
        return []
    }
  })
  return pairs.map((line) => ({
    ...line,
    curved: pairs.some((other) => other.from === line.to && other.to === line.from),
  }))
}

/** Fluent message id naming the announced command. */
export function intentMessage({ command }: AnnouncedIntent): string {
  switch (command.type) {
    case 'action':
      return `action-${command.id}`
    case 'item':
      return `item-${command.id}`
  }
}
