/** A skill's cell in the tree grid: column and row across every path. */
export interface Cell {
  id: string
  column: number
  row: number
}

export type Direction = 'up' | 'down' | 'left' | 'right'

/**
 * The skill an arrow moves the cursor to: the nearest one that way (same
 * row or column first, then the closest), or the same one at an edge.
 *
 * @example
 * moveInTree(cells, 'heavy-strike', 'right') // → 'armor-break'
 */
export function moveInTree(cells: readonly Cell[], from: string, direction: Direction): string {
  const here = cells.find((c) => c.id === from)
  if (here === undefined) return cells[0]?.id ?? from
  const ahead = cells.filter((c) => {
    switch (direction) {
      case 'up':
        return c.row < here.row
      case 'down':
        return c.row > here.row
      case 'left':
        return c.row === here.row && c.column < here.column
      case 'right':
        return c.row === here.row && c.column > here.column
    }
  })
  const along = direction === 'up' || direction === 'down'
  const distance = (c: Cell) =>
    along
      ? Math.abs(c.row - here.row) * 10 + Math.abs(c.column - here.column)
      : Math.abs(c.column - here.column)
  const best = ahead.toSorted((a, b) => distance(a) - distance(b))[0]
  return best?.id ?? from
}
