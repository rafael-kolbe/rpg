import type { InstanceView } from '../protocol/generated/InstanceView.ts'
import type { NodeId } from '../protocol/generated/NodeId.ts'
import type { NodeView } from '../protocol/generated/NodeView.ts'

/** A direction pressed on the map. */
export type Direction = 'up' | 'down' | 'left' | 'right'

const VECTORS: Record<Direction, [number, number]> = {
  up: [0, -1],
  down: [0, 1],
  left: [-1, 0],
  right: [1, 0],
}

/** Least alignment (cosine) between a direction and a trail to follow it. */
const MIN_ALIGNMENT = 0.35

/**
 * Nodes one trail away from `from`. Closed trails count: trying one shows
 * why it is closed (the server answers with a notice or a scene).
 */
export function neighborsOf(instance: InstanceView, from: NodeId): NodeView[] {
  const ids = instance.trails.flatMap((trail) => {
    if (trail.a === from) return [trail.b]
    if (trail.b === from) return [trail.a]
    return []
  })
  return instance.nodes.filter((node) => ids.includes(node.id))
}

/**
 * The neighbor of `from` that lies most in `direction` (screen coordinates,
 * y down), or `null` when no trail goes roughly that way.
 */
export function neighborToward(
  instance: InstanceView,
  from: NodeId,
  direction: Direction,
): NodeView | null {
  const origin = instance.nodes.find((node) => node.id === from)
  if (!origin) return null
  const [vx, vy] = VECTORS[direction]
  let best: { node: NodeView; alignment: number } | null = null
  for (const node of neighborsOf(instance, from)) {
    const dx = node.x - origin.x
    const dy = node.y - origin.y
    const length = Math.hypot(dx, dy)
    if (length === 0) continue
    const alignment = (dx * vx + dy * vy) / length
    if (alignment >= MIN_ALIGNMENT && (best === null || alignment > best.alignment)) {
      best = { node, alignment }
    }
  }
  return best?.node ?? null
}

/** Arrows for the eight directions, clockwise from up. */
const ARROWS = ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'] as const

/** Clockwise angle from up, in turns (0 to 1), of the way from `a` to `b`. */
function turnsFrom(a: NodeView, b: NodeView): number {
  const turns = Math.atan2(b.x - a.x, a.y - b.y) / (2 * Math.PI)
  return (turns + 1) % 1
}

/** The arrow pointing from `a` to `b` on screen. */
export function arrowBetween(a: NodeView, b: NodeView): string {
  return ARROWS[Math.round(turnsFrom(a, b) * 8) % 8] ?? '↑'
}

/**
 * Where the party can try to walk from `from` in one step: neighbors (a
 * closed trail answers why when tried), not behind a barrier, clockwise from
 * up (the order a compass reads them).
 */
export function walkableFrom(instance: InstanceView, from: NodeId): NodeView[] {
  const origin = instance.nodes.find((node) => node.id === from)
  if (!origin) return []
  return neighborsOf(instance, from)
    .filter((node) => node.fog !== 'barrier')
    .toSorted((a, b) => turnsFrom(origin, a) - turnsFrom(origin, b))
}

/**
 * Whether monsters roam an open trail touching `at`: Ambush can find them
 * there without walking.
 */
export function monstersAround(instance: InstanceView, at: NodeId): boolean {
  return instance.trails.some(
    (trail) => trail.open && trail.wild && (trail.a === at || trail.b === at),
  )
}
