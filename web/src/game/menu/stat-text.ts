/** A piece's numbers that are percents: their unit goes on the value. */
const PERCENT_STATS: ReadonlySet<string> = new Set([
  'accuracy',
  'criticalChance',
  'criticalDamage',
  'evasion',
  'hpPercent',
  'mpPercent',
])

/**
 * A number of a piece or a bonus as shown beside its name: with `%` when it
 * is a percent (the label leaves the unit out: "Critical Chance 3%").
 *
 * @example
 * statValue('criticalChance', 3) // → '3%'
 * statValue('agility', 2) // → '2'
 */
export function statValue(name: string, value: number): string {
  return PERCENT_STATS.has(name) ? `${value}%` : `${value}`
}
