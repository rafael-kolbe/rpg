import type { CSSProperties } from 'react'

import type { WikiInstance } from '../protocol/generated/WikiInstance.ts'
import type { WikiNode } from '../protocol/generated/WikiNode.ts'

interface Props {
  instance: WikiInstance
  /** A node's name, for its tooltip. */
  nameOf: (node: WikiNode) => string
}

/**
 * The place drawn small: its ground, its trails and its points, each point
 * numbered as in the index below and leading to its box. A point only seen
 * from a neighbor shows as "?", so no trail seems to lead nowhere.
 */
export function InstanceMiniMap({ instance, nameOf }: Props) {
  const byId = new Map<string, { x: number; y: number }>([
    ...instance.nodes.map((node) => [node.id, node] as const),
    ...instance.glimpsed.map((node) => [node.id, node] as const),
  ])
  return (
    <svg
      className="wk-minimap"
      viewBox="0 0 1000 1000"
      style={{ '--ground': `var(--terrain-${instance.terrain})` } as CSSProperties}
      data-testid="wiki-minimap"
    >
      <rect className="wk-minimap__ground" width="1000" height="1000" rx="24" />
      {instance.trails.map(([a, b]) => {
        const from = byId.get(a)
        const to = byId.get(b)
        if (from === undefined || to === undefined) return null
        return (
          <line
            key={`${a}-${b}`}
            className="wk-minimap__trail"
            x1={from.x}
            y1={from.y}
            x2={to.x}
            y2={to.y}
          />
        )
      })}
      {instance.glimpsed.map((node) => (
        <g key={node.id} className="wk-minimap__node wk-minimap__node--glimpsed">
          <circle cx={node.x} cy={node.y} r="24" />
          <text x={node.x} y={node.y + 10} textAnchor="middle">
            ?
          </text>
        </g>
      ))}
      {instance.nodes.map((node, index) => (
        <a key={node.id} href={`#${node.id}`} className="wk-minimap__node">
          <title>{nameOf(node)}</title>
          <circle cx={node.x} cy={node.y} r="30" />
          <text x={node.x} y={node.y + 11} textAnchor="middle">
            {index + 1}
          </text>
        </a>
      ))}
    </svg>
  )
}
