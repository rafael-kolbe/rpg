/**
 * The entries of a spell, technic or item grid: what the hero has, in the
 * order of `order` (`content/menus.json`), packed with no gaps. Known
 * entries missing from `order` come last.
 *
 * @example
 * menuOrder(['fire', 'ice', 'thunder'], ['thunder', 'fire']) // → ['fire', 'thunder']
 */
export function menuOrder<Id extends string>(order: readonly Id[], known: readonly Id[]): Id[] {
  return [...order.filter((id) => known.includes(id)), ...known.filter((id) => !order.includes(id))]
}
