/**
 * The cells of a fixed-place menu: `order` with each entry the hero does not
 * have (yet) left as a gap (`null`), so every spell keeps its place for every
 * hero. Known entries missing from `order` come after it; gaps after the
 * last known entry are dropped.
 */
export function menuGrid<Id extends string>(
  order: readonly Id[],
  known: readonly Id[],
): (Id | null)[] {
  const cells: (Id | null)[] = order.map((id) => (known.includes(id) ? id : null))
  cells.push(...known.filter((id) => !order.includes(id)))
  while (cells.length > 0 && cells.at(-1) === null) cells.pop()
  return cells
}
