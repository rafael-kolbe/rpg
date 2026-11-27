/**
 * Content data written out for the author: `{type: "physical_damage",
 * power: 16}` reads "physical damage · power 16". Nested values are written
 * the same way, in parentheses.
 */
export function rawText(value: unknown): string {
  if (value === null || value === undefined) return ''
  if (Array.isArray(value)) return value.map(rawText).join(', ')
  if (typeof value !== 'object') return String(value).replaceAll('_', ' ')
  return Object.entries(value)
    .map(([key, inner]) => {
      if (key === 'type') return String(inner).replaceAll('_', ' ')
      const text =
        typeof inner === 'object' && inner !== null ? `(${rawText(inner)})` : rawText(inner)
      return `${key} ${text}`
    })
    .join(' · ')
}

/** One rule of a monster script, as the wiki lists it. */
interface ScriptRule {
  when: string
  act: string
  weight: number
}

/** A script phase: the rules used from `fromHpPercent` down. */
export interface ScriptPhase {
  fromHpPercent: number
  rules: ScriptRule[]
}

/** A rule drawn by weight rather than one with a condition. */
function isAlways(when: unknown): boolean {
  return (
    when === undefined ||
    (typeof when === 'object' && when !== null && 'type' in when && when.type === 'always')
  )
}

interface RawRule {
  when?: unknown
  weight?: number
  act?: { type?: string; id?: string }
}

/**
 * The phases of a monster script (`WikiMonster.ai`, untyped on the wire),
 * with each rule's condition written out and its act as the id of what it
 * uses (`attack` for the basic attack).
 */
export function scriptPhases(ai: unknown): ScriptPhase[] {
  if (typeof ai !== 'object' || ai === null || !('phases' in ai)) return []
  const phases = (ai as { phases: { fromHpPercent: number; rules: RawRule[] }[] }).phases
  return phases.map((phase) => ({
    fromHpPercent: phase.fromHpPercent,
    rules: phase.rules.map((rule) => ({
      when: isAlways(rule.when) ? '' : rawText(rule.when),
      act: rule.act?.id ?? rule.act?.type ?? '',
      weight: rule.weight ?? 1,
    })),
  }))
}
