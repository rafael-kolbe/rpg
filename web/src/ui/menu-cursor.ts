/** A direction the cursor of a menu can move in. */
export type CursorMove = 'up' | 'down' | 'left' | 'right'

/**
 * Where a menu cursor lands after one move. `present` holds one flag per cell
 * in reading order (`false` is a gap), `columns` cells per row. Left and
 * right walk the cells in reading order, so the end of a row leads to the
 * next; up and down keep the column and change row. Gaps are skipped and
 * both wrap around; with nowhere to go the cursor stays.
 */
export function moveCursor(
  present: readonly boolean[],
  columns: number,
  from: number,
  move: CursorMove,
): number {
  const count = present.length
  if (count === 0) return from
  if (move === 'left' || move === 'right') {
    const step = move === 'right' ? 1 : -1
    for (let offset = 1; offset < count; offset++) {
      const index = (((from + step * offset) % count) + count) % count
      if (present[index]) return index
    }
    return from
  }
  const rows = Math.ceil(count / columns)
  const column = from % columns
  const row = Math.floor(from / columns)
  const step = move === 'down' ? 1 : -1
  for (let offset = 1; offset < rows; offset++) {
    const index = ((((row + step * offset) % rows) + rows) % rows) * columns + column
    if (present[index]) return index
  }
  return from
}
