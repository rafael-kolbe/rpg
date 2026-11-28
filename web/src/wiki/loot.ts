import type { DropKind } from '../protocol/generated/DropKind.ts'
import type { WikiDrop } from '../protocol/generated/WikiDrop.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'

/** A monster that drops something, and how. */
export interface Dropper {
  monster: WikiMonster
  drop: WikiDrop
}

/**
 * The monsters that drop the item or piece of equipment `id`, most likely
 * first: the other way round of each monster's loot.
 *
 * @example
 * droppersOf(wiki.monsters, 'item', 'potion') // → the goblin (10%), …
 */
export function droppersOf(monsters: WikiMonster[], kind: DropKind, id: string): Dropper[] {
  return monsters
    .flatMap((monster) =>
      monster.loot
        .filter((drop) => drop.kind === kind && drop.id === id)
        .map((drop) => ({ monster, drop })),
    )
    .toSorted((a, b) => b.drop.chance - a.drop.chance)
}

/**
 * How many of a drop come: "2", or "1–3" for a range.
 *
 * @example
 * countText(1, 3) // → '1–3'
 */
export function countText(min: number, max: number): string {
  return min === max ? String(min) : `${min}–${max}`
}
