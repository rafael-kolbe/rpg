/** A part of the wiki: a list, or the page of one entry. */
export type WikiSection =
  | 'monsters'
  | 'items'
  | 'equipment'
  | 'loot'
  | 'actions'
  | 'classes'
  | 'instances'
  | 'elements'
  | 'statuses'
  | 'calculator'
  | 'search'

const SECTIONS: readonly WikiSection[] = [
  'monsters',
  'items',
  'equipment',
  'loot',
  'actions',
  'classes',
  'instances',
  'elements',
  'statuses',
  'calculator',
  'search',
]

/** Where a wiki path leads. */
export interface WikiRoute {
  /** The author's whole wiki (`/sandbox/wiki`), not a player's. */
  whole: boolean
  section: WikiSection
  /** The entry whose page is open, or `null` for the list. */
  id: string | null
}

/**
 * Reads a wiki path: `/wiki`, `/sandbox/wiki`, then an optional section
 * (`/monsters`) and entry (`/monsters/goblin`). The bare wiki opens the
 * monsters. `null` for any other path.
 *
 * @example
 * parseWikiPath('/sandbox/wiki/items/potion') // → { whole: true, section: 'items', id: 'potion' }
 */
export function parseWikiPath(path: string): WikiRoute | null {
  const match = /^\/(sandbox\/)?wiki(?:\/([a-z]+)(?:\/([a-z0-9-]+))?)?\/?$/.exec(path)
  if (!match) return null
  const section = (match[2] ?? 'monsters') as WikiSection
  if (!SECTIONS.includes(section)) return null
  return { whole: match[1] !== undefined, section, id: match[3] ?? null }
}

/**
 * The path of a wiki list (`id` absent) or entry page.
 *
 * @example
 * wikiHref(false, 'monsters', 'goblin') // → '/wiki/monsters/goblin'
 */
export function wikiHref(whole: boolean, section: WikiSection, id?: string): string {
  const base = whole ? '/sandbox/wiki' : '/wiki'
  return id === undefined ? `${base}/${section}` : `${base}/${section}/${id}`
}
