/**
 * Whether any of `texts` contains `query`, ignoring case; an empty query
 * matches all.
 *
 * @example
 * matchesQuery('gob', 'goblin', 'Goblin') // → true
 */
export function matchesQuery(query: string, ...texts: string[]): boolean {
  const wanted = query.trim().toLowerCase()
  return wanted === '' || texts.some((text) => text.toLowerCase().includes(wanted))
}
