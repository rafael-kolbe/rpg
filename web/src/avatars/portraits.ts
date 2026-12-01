/** Every portrait drawing, by file: `./art/<name message id>.svg`. */
const ART: Record<string, string> = import.meta.glob('./art/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
})

/**
 * The URL of the portrait of whoever `nameId` names (`hero-lyra`,
 * `monster-goblin`, `npc-delia`), or `undefined` when none is drawn yet.
 *
 * @example
 * portraitOf('monster-goblin') // → '/assets/monster-goblin-….svg'
 */
export function portraitOf(nameId: string): string | undefined {
  return ART[`./art/${nameId}.svg`]
}

/** The name ids that have a portrait. */
export function drawnPortraits(): string[] {
  return Object.keys(ART).map((path) => path.slice('./art/'.length, -'.svg'.length))
}
