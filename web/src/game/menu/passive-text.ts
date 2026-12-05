import type { Passive } from '../../protocol/generated/Passive.ts'
import type { TranslationArgs } from '../../i18n/locales.ts'

type Translate = (id: string, args?: TranslationArgs) => string

/**
 * What a passive does, in words: its message `ui-passive-<type>` with its
 * numbers, and its race, size, element, status or action named.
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
  if ('status' in passive) args.status = t(`ui-status-${passive.status}`)
  if ('action' in passive) args.action = t(`action-${passive.action}`)
  return t(`ui-passive-${type}`, args)
}
