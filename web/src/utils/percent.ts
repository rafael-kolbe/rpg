/**
 * `value` as a percentage of `max`, clamped to 0–100. A `max` of 0 or less
 * gives 0 (nothing to fill), so callers need no division guard.
 *
 * @example
 * percentOf(30, 120) // → 25
 * percentOf(150, 100) // → 100
 * percentOf(5, 0) // → 0
 */
export function percentOf(value: number, max: number): number {
  if (max <= 0) return 0
  return Math.min(100, Math.max(0, (value * 100) / max))
}

/**
 * Basis points (hundredths of a percent: 1 = 0.01%, 10 000 = 100%) as a
 * percentage text, without trailing zeros.
 *
 * @example
 * basisPointsAsPercent(2500) // → '25%'
 * basisPointsAsPercent(5) // → '0.05%'
 * basisPointsAsPercent(150) // → '1.5%'
 */
export function basisPointsAsPercent(basisPoints: number): string {
  return `${Number((basisPoints / 100).toFixed(2))}%`
}
