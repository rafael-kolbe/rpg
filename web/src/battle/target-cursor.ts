import type { CursorMove } from '../ui/menu-cursor.ts'

/** A target and where it stands on screen, in grid steps. */
export interface Spot<T> {
  target: T
  /** Left to right across the whole field. */
  x: number
  /** Top to bottom. */
  y: number
}

/**
 * Where the target cursor lands after one arrow key. Up and down change
 * row, left and right change column, as the targets stand on screen: the
 * nearest one that way wins (fewest steps that way, then the fewest across).
 * Past the edge it wraps to the far side, as close to the same line as it
 * can. Alone, the cursor stays.
 */
export function moveTarget<T>(spots: readonly Spot<T>[], from: T, move: CursorMove): T {
  const here = spots.find((spot) => spot.target === from)
  if (here === undefined) return from
  const vertical = move === 'up' || move === 'down'
  const sign = move === 'down' || move === 'right' ? 1 : -1
  const along = (spot: Spot<T>) => (vertical ? spot.y - here.y : spot.x - here.x) * sign
  const across = (spot: Spot<T>) => Math.abs(vertical ? spot.x - here.x : spot.y - here.y)
  const others = spots.filter((spot) => spot !== here)
  const ahead = others.filter((spot) => along(spot) > 0)
  // Ahead, the nearest wins; wrapping, the farthest the other way (the
  // lowest `along` either way).
  const pool = ahead.length > 0 ? ahead : others.filter((spot) => along(spot) < 0)
  const best = pool.reduce<Spot<T> | null>((chosen, spot) => {
    if (chosen === null) return spot
    const key = [along(spot), across(spot)] as const
    const top = [along(chosen), across(chosen)] as const
    return key[0] < top[0] || (key[0] === top[0] && key[1] < top[1]) ? spot : chosen
  }, null)
  return best?.target ?? from
}
