import type { BountyView } from '../../protocol/generated/BountyView.ts'
import type { Passive } from '../../protocol/generated/Passive.ts'
import { basisPointsAsPercent } from '../../utils/percent.ts'
import type { TranslationArgs } from '../../i18n/locales.ts'

type Translate = (id: string, args?: TranslationArgs) => string

/**
 * What a passive does, in words: its message `ui-passive-<type>` with its
 * numbers, and its race, size, element, status or action named (a status
 * also by its id, `kind`: a boost to Burn reads apart from the others).
 */
export function passiveText(passive: Passive, t: Translate): string {
  const { type, ...fields } = passive
  const args: TranslationArgs = {}
  for (const [name, value] of Object.entries(fields)) {
    if (typeof value === 'number') args[name] = value
  }
  if ('race' in passive) args.race = t(`race-${passive.race}`)
  if ('size' in passive) args.size = t(`ui-size-${passive.size}`)
  if ('element' in passive) args.element = t(`ui-element-${passive.element}`)
  if ('status' in passive) {
    args.status = t(`ui-status-${passive.status}`)
    args.kind = passive.status
  }
  if ('action' in passive) args.action = t(`action-${passive.action}`)
  return t(`ui-passive-${type}`, args)
}

/**
 * What a bounty carves, in words: the race, the item and its chance
 * (`Beasts may leave Light Health Potion (5%)`).
 */
export function bountyText(bounty: BountyView, t: Translate): string {
  return t('ui-bounty', {
    race: t(`race-${bounty.race}`),
    item: t(`item-${bounty.item}`),
    chance: basisPointsAsPercent(bounty.chance),
  })
}
