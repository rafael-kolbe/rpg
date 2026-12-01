import type { DamagePoint } from '../protocol/generated/DamagePoint.ts'

/** The plot's box inside the SVG, in its own units. */
export const CHART = { width: 640, height: 280, left: 52, right: 12, top: 12, bottom: 32 }

/** The average of a blow's rolls. */
export function averageOf(point: DamagePoint): number {
  return Math.round((point.min + point.max) / 2)
}

/**
 * A round top for the damage axis, above `highest`, and the ticks up to it
 * (1, 2 or 5 times a power of ten apart, about five of them).
 */
export function axisOf(highest: number): { top: number; ticks: number[] } {
  if (highest <= 0) return { top: 10, ticks: [0, 5, 10] }
  const rough = highest / 5
  const power = 10 ** Math.floor(Math.log10(rough))
  const step = [1, 2, 5, 10].map((m) => m * power).find((s) => s >= rough) ?? power * 10
  const top = Math.ceil(highest / step) * step
  const ticks = Array.from({ length: Math.round(top / step) + 1 }, (_, i) => i * step)
  return { top, ticks }
}

/** Where `level` (1–99) falls across the plot. */
export function xOf(level: number): number {
  const span = CHART.width - CHART.left - CHART.right
  return CHART.left + ((level - 1) / 98) * span
}

/** Where `damage` falls up the plot, for an axis topped at `top`. */
export function yOf(damage: number, top: number): number {
  const span = CHART.height - CHART.top - CHART.bottom
  return CHART.top + span - (Math.min(damage, top) / top) * span
}

/** The level under a point `x` across the SVG, 1–99. */
export function levelAt(x: number): number {
  const span = CHART.width - CHART.left - CHART.right
  return Math.min(99, Math.max(1, Math.round(1 + ((x - CHART.left) / span) * 98)))
}
