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
