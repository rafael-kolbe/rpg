/**
 * Where combatants stand on their side of the field: an invisible grid of 5
 * rows (1–5, top to bottom) by 3 columns, read A, B, C | C, B, A across the
 * field (A at the outer edge, C nearest the middle). Each number of
 * combatants has fixed cells, so the same fight always looks the same.
 */
export interface Cell {
  /** 0 = A (outer edge), 1 = B, 2 = C (nearest the middle). */
  column: number
  /** 0 = row 1 (top) to 4 = row 5 (bottom). */
  row: number
}

const LAYOUTS: string[] = [
  'A3',
  'A2 A4',
  'A2 A3 A4',
  'A1 A5 B2 B4',
  'A1 A3 A5 B2 B4',
  'A1 A3 A5 B2 B3 B4',
  'A1 A2 A4 A5 B2 B3 B4',
  'A1 A2 A4 A5 B2 B3 B4 C3',
  'A1 A2 A4 A5 B2 B3 B4 C1 C5',
  'A1 A2 A4 A5 B1 B3 B5 C2 C3 C4',
  'A1 A2 A3 A4 A5 B1 B2 B4 B5 C2 C4',
  'A1 A2 A3 A4 A5 B1 B2 B4 B5 C2 C3 C4',
  'A1 A2 A3 A4 A5 B1 B2 B3 B4 B5 C1 C3 C5',
  'A1 A2 A3 A4 A5 B1 B2 B3 B4 B5 C1 C2 C4 C5',
  'A1 A2 A3 A4 A5 B1 B2 B3 B4 B5 C1 C2 C3 C4 C5',
]

const columnOf = (name: string) => name.charCodeAt(0) - 'A'.charCodeAt(0)

/** The cell of the `index`-th of `count` combatants on a side (up to 15). */
export function cellOf(count: number, index: number): Cell {
  const layout = LAYOUTS[Math.min(Math.max(count, 1), LAYOUTS.length) - 1] ?? 'A3'
  const names = layout.split(' ')
  const name = names[Math.min(index, names.length - 1)] ?? 'A3'
  return { column: columnOf(name), row: Number(name.slice(1)) - 1 }
}

/**
 * How large the combatants are drawn, from the larger side's size: few
 * fighters get room to be read at a glance, a crowd shrinks to fit.
 */
export function cardScale(largestSide: number): number {
  if (largestSide <= 3) return 1.3
  if (largestSide <= 6) return 1.12
  return 1
}
