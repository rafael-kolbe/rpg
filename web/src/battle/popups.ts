import type { BattleEvent } from '../protocol/generated/BattleEvent.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'
import type { CombatantId } from '../protocol/generated/CombatantId.ts'
import type { Element } from '../protocol/generated/Element.ts'
import type { ItemId } from '../protocol/generated/ItemId.ts'
import type { StatusKind } from '../protocol/generated/StatusKind.ts'

/** How long a number stays over a combatant. */
export const NUMBER_MS = 1200
/** How long a word (Miss, a status name…) stays over a combatant. */
export const TEXT_MS = 1000
/**
 * Time between two numbers over the same combatant from one update (the
 * hits of a combo, an echo): they come one after the other, never piled up.
 */
export const NUMBER_GAP_MS = 500

/** A number drawn over a combatant for a moment. */
interface NumberPopup {
  key: string
  target: CombatantId
  /** `total`: the sum of an action's blows on one target, above them. */
  kind: 'damage' | 'critical' | 'poison' | 'heal' | 'mp' | 'total'
  amount: number
  /** Element of the damage: picks the number's color. */
  element?: Element
  /**
   * For `total`: the blow it shows with, how many blows it adds up, and
   * whether it is the last sum.
   */
  sums?: { with: string; hits: number; last: boolean }
}

/** A word drawn over a combatant for a moment. */
interface TextPopup {
  key: string
  target: CombatantId
  kind:
    | 'miss'
    | 'dodge'
    | 'blocked'
    | 'weak'
    | 'resist'
    | 'immune'
    | 'status'
    | 'status-resisted'
    | 'status-immune'
    | 'stolen'
    | 'recovered'
    | 'paralyzed'
    | 'echo'
  /** The status named, for `status`, `status-resisted` and `status-immune`. */
  status?: StatusKind
  /** Element of the hit, for `weak`, `resist`, `immune` and `blocked`: picks the color. */
  element?: Element
  /** The item taken or taken back, for `stolen` and `recovered`. */
  item?: ItemId
}

/** Something drawn over a combatant for a moment. */
export type Popup = NumberPopup | TextPopup

/** A popup, when it shows (in ms from now) and for how long. */
export interface Timed {
  popup: Popup
  delay: number
  lasts: number
}

/** Animation played over each target when an action starts. */
export interface Strike {
  key: string
  target: CombatantId
  kind: 'slash' | 'spell' | 'item'
}

/**
 * Turns one update's events into popups and strike animations. Damage takes
 * the element it struck with, else that of the action that caused it (the
 * last one started before it); a plain blow stays white.
 * When an action lands more than one blow on a target, each blow shows, and
 * from the second on a combo: how many and their sum so far.
 */
export function effectsOf(
  batchId: number,
  events: BattleEvent[],
  catalog: Catalog,
): { popups: Popup[]; strikes: Strike[] } {
  const popups: Popup[] = []
  const strikes: Strike[] = []
  let element: Element | null = null
  // Damage of the current action on each target, to sum its blows.
  let blows = new Map<CombatantId, { key: string; amount: number }[]>()
  // The combo: from the second blow on, how many landed and their sum,
  // shown with each blow, so both grow as they land.
  const sumBlows = () => {
    for (const [target, landed] of blows) {
      let sum = 0
      landed.forEach(({ key, amount }, n) => {
        sum += amount
        if (n === 0) return
        popups.push({
          key: `${key}-total`,
          target,
          kind: 'total',
          amount: sum,
          sums: { with: key, hits: n + 1, last: n === landed.length - 1 },
        })
      })
    }
    blows = new Map()
  }
  events.forEach((event, index) => {
    const key = `${batchId}-${index}`
    switch (event.type) {
      case 'action_started': {
        sumBlows()
        const info = catalog.actions[event.action]
        const category = info?.category
        element = info?.element ?? null
        const kind =
          category === 'magic' ? 'spell' : category === 'item' ? 'item' : ('slash' as const)
        for (const target of event.targets) strikes.push({ key: `${key}-${target}`, target, kind })
        break
      }
      case 'set_off': {
        // A piece of gear casts on its own: a spell's flash on its target.
        sumBlows()
        element = catalog.actions[event.action]?.element ?? null
        strikes.push({ key: `${key}-${event.target}`, target: event.target, kind: 'spell' })
        break
      }
      case 'damaged': {
        // The blow's own element (a weapon's, an arrow's), else its action's.
        const struck = event.element ?? element
        const colored = struck !== null ? { element: struck } : {}
        // Nothing got through: the word alone, never a 0.
        if (event.affinity === 'immune') {
          popups.push({ key, target: event.target, kind: 'immune', ...colored })
          break
        }
        popups.push({
          key,
          target: event.target,
          kind: event.critical ? 'critical' : 'damage',
          amount: event.amount,
          ...colored,
        })
        blows.set(event.target, [...(blows.get(event.target) ?? []), { key, amount: event.amount }])
        if (event.affinity !== null) {
          popups.push({
            key: `${key}-affinity`,
            target: event.target,
            kind: event.affinity,
            ...colored,
          })
        }
        break
      }
      case 'poison_damaged':
        popups.push({ key, target: event.target, kind: 'poison', amount: event.amount })
        break
      case 'burn_damaged':
        popups.push(
          event.affinity === 'immune'
            ? { key, target: event.target, kind: 'immune', element: 'fire' }
            : { key, target: event.target, kind: 'damage', amount: event.amount, element: 'fire' },
        )
        if (event.affinity !== null && event.affinity !== 'immune') {
          popups.push({
            key: `${key}-affinity`,
            target: event.target,
            kind: event.affinity,
            element: 'fire',
          })
        }
        break
      case 'healed':
      case 'regenerated':
        popups.push({ key, target: event.target, kind: 'heal', amount: event.amount })
        break
      case 'revived':
        popups.push({ key, target: event.target, kind: 'heal', amount: event.hp })
        break
      case 'mp_restored':
        popups.push({ key, target: event.target, kind: 'mp', amount: event.amount })
        break
      case 'missed':
        popups.push({ key, target: event.target, kind: 'miss' })
        break
      case 'dodged':
        popups.push({ key, target: event.target, kind: 'dodge' })
        break
      case 'element_blocked':
        popups.push({ key, target: event.target, kind: 'blocked', element: event.element })
        break
      case 'status_applied':
        popups.push({ key, target: event.target, kind: 'status', status: event.status })
        break
      case 'status_resisted':
        popups.push({ key, target: event.target, kind: 'status-resisted', status: event.status })
        break
      case 'status_immune':
        popups.push({ key, target: event.target, kind: 'status-immune', status: event.status })
        break
      case 'stole':
        popups.push({ key, target: event.target, kind: 'stolen', item: event.item })
        break
      case 'action_failed':
        if (event.reason === 'paralyzed') {
          popups.push({ key, target: event.actor, kind: 'paralyzed' })
        }
        break
      case 'recovered':
        popups.push({ key, target: event.combatant, kind: 'recovered', item: event.item })
        break
      case 'echoed':
        popups.push({ key, target: event.actor, kind: 'echo' })
        break
      default:
        break
    }
  })
  sumBlows()
  return { popups, strikes }
}

/**
 * The Fluent message of a word popup and its arguments (still message ids:
 * `item` an item's name, `status` a status's).
 */
export function wordOf(popup: TextPopup): { id: string; item?: string; status?: string } {
  if (popup.kind === 'status') return { id: `ui-status-${popup.status}` }
  if (popup.kind === 'status-resisted' || popup.kind === 'status-immune') {
    return { id: `ui-popup-${popup.kind}`, status: `ui-status-${popup.status}` }
  }
  if (popup.kind === 'stolen' || popup.kind === 'recovered') {
    return { id: `ui-popup-${popup.kind}`, item: `item-${popup.item}` }
  }
  return { id: `ui-popup-${popup.kind}` }
}

/** Whether `popup` is a word rather than a number. */
export function isText(popup: Popup): popup is TextPopup {
  return !('amount' in popup)
}

/**
 * When each popup shows. The first number over a combatant shows at once,
 * the next ones of the same update {@link NUMBER_GAP_MS} apart (each running
 * sum of blows with its blow, until the next sum); a word waits
 * until everything over its target has left (the numbers of the same
 * action, the words before it), so words come one at a time. `freeAt`
 * holds, per combatant, the time its last popup leaves, and is moved
 * forward.
 */
export function schedule(popups: Popup[], now: number, freeAt: Map<CombatantId, number>): Timed[] {
  const timed: Timed[] = []
  const numbersOver = new Map<CombatantId, number>()
  const blowAt = new Map<string, number>()
  for (const popup of popups.filter((p) => !isText(p) && p.kind !== 'total')) {
    const before = numbersOver.get(popup.target) ?? 0
    numbersOver.set(popup.target, before + 1)
    const delay = before * NUMBER_GAP_MS
    blowAt.set(popup.key, delay)
    timed.push({ popup, delay, lasts: NUMBER_MS })
    freeAt.set(popup.target, Math.max(freeAt.get(popup.target) ?? now, now + delay + NUMBER_MS))
  }
  // A running sum shows with its blow and gives way to the next one; the
  // last stays as long as a number.
  for (const popup of popups) {
    if (isText(popup) || popup.kind !== 'total') continue
    const delay = blowAt.get(popup.sums?.with ?? '') ?? 0
    timed.push({ popup, delay, lasts: popup.sums?.last === false ? NUMBER_GAP_MS : NUMBER_MS })
  }
  for (const popup of popups.filter(isText)) {
    const start = Math.max(freeAt.get(popup.target) ?? now, now)
    timed.push({ popup, delay: start - now, lasts: TEXT_MS })
    freeAt.set(popup.target, start + TEXT_MS)
  }
  return timed
}
