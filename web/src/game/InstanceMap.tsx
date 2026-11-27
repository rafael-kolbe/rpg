import type { InstanceView } from '../protocol/generated/InstanceView.ts'
import type { NodeId } from '../protocol/generated/NodeId.ts'
import type { Sky } from '../protocol/generated/Sky.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { classNames } from '../utils/class-names.ts'
import { neighborsOf } from './map-nav.ts'
import { nodeName } from './node-name.ts'
import { NodeIcon } from './NodeIcon.tsx'

interface Props {
  instance: InstanceView
  position: NodeId
  /** The destination under the Move list's cursor: lit, with its trail. */
  aimed: NodeId | null
  /** Weather and time of day. */
  sky: Sky
  onMove: (node: NodeId) => void
  onInteract: () => void
}

/** Fog cleared around a visited node, and around a glimpsed one. */
const CLEAR_EXPLORED = 190
const CLEAR_GLIMPSED = 95

/**
 * Where a node's name goes: under the icon, or above it near the bottom
 * edge; anchored inward near the sides, so it never leaves the map.
 */
function labelPlace(x: number, y: number) {
  const anchor: 'start' | 'end' | 'middle' = x < 150 ? 'start' : x > 850 ? 'end' : 'middle'
  const shift = anchor === 'start' ? -30 : anchor === 'end' ? 30 : 0
  return { x: shift, y: y > 920 ? -40 : 44, textAnchor: anchor }
}

/**
 * The close-up map: trails, nodes and the fog of war, seen from above,
 * under the sky the story set (rain, night). Clicking a neighbor walks there;
 * clicking the current node uses it.
 */
export function InstanceMap({ instance, position, aimed, sky, onMove, onInteract }: Props) {
  const { t } = useTranslation()
  const byId = new Map(instance.nodes.map((node) => [node.id, node]))
  const reachable = new Set(neighborsOf(instance, position).map((node) => node.id))
  const fogId = `fog-${instance.id}`

  return (
    <svg
      className={`instance-map instance-map--${instance.terrain}`}
      viewBox="0 0 1000 1000"
      data-testid="instance-map"
    >
      <defs>
        <filter id="fog-soften" x="-20%" y="-20%" width="140%" height="140%">
          <feGaussianBlur stdDeviation="45" />
        </filter>
        <mask id={fogId}>
          <rect width="1000" height="1000" fill="white" />
          <g filter="url(#fog-soften)">
            {instance.nodes.map((node) => (
              <circle
                key={node.id}
                cx={node.x}
                cy={node.y}
                r={node.fog === 'explored' ? CLEAR_EXPLORED : CLEAR_GLIMPSED}
                fill="black"
              />
            ))}
          </g>
        </mask>
      </defs>
      <rect className="instance-map__ground" width="1000" height="1000" />
      {instance.trails.map((trail) => {
        const a = byId.get(trail.a)
        const b = byId.get(trail.b)
        if (!a || !b) return null
        return (
          <line
            key={`${trail.a}-${trail.b}`}
            className={classNames(
              'trail',
              !trail.open && 'trail--closed',
              aimed !== null &&
                [trail.a, trail.b].includes(aimed) &&
                [trail.a, trail.b].includes(position) &&
                'trail--aimed',
            )}
            x1={a.x}
            y1={a.y}
            x2={b.x}
            y2={b.y}
          />
        )
      })}
      <rect className="instance-map__fog" width="1000" height="1000" mask={`url(#${fogId})`} />
      {sky === 'night_rain' && <rect className="instance-map__night" width="1000" height="1000" />}
      {sky !== 'clear' && (
        <g className="instance-map__rain" data-testid="rain">
          <defs>
            <pattern
              id={`rain-${instance.id}`}
              width="60"
              height="60"
              patternUnits="userSpaceOnUse"
            >
              <path d="M10 0 L4 18 M40 25 L34 43" />
            </pattern>
          </defs>
          <rect x="-60" y="-60" width="1120" height="1120" fill={`url(#rain-${instance.id})`} />
        </g>
      )}
      {instance.nodes.map((node) => {
        const here = node.id === position
        const canWalk = reachable.has(node.id) && node.fog !== 'barrier'
        const name = nodeName(node, t)
        return (
          <g
            key={node.id}
            className={classNames(
              'map-node',
              here && 'map-node--here',
              canWalk && 'map-node--reachable',
              node.id === aimed && 'map-node--aimed',
              node.closed && 'map-node--closed',
            )}
            transform={`translate(${node.x} ${node.y})`}
            onClick={() => {
              if (here) onInteract()
              else if (canWalk) onMove(node.id)
            }}
            data-testid={`node-${node.id}`}
            role={here || canWalk ? 'button' : undefined}
            aria-label={name ?? node.id}
          >
            {here && <circle className="map-node__marker" r="32" />}
            {node.id === aimed && <circle className="map-node__aim" r="34" />}
            <NodeIcon node={node} />
            {name !== null && (
              <text className="map-node__name" {...labelPlace(node.x, node.y)}>
                {name}
              </text>
            )}
          </g>
        )
      })}
    </svg>
  )
}
