import type { NodeView } from '../protocol/generated/NodeView.ts'

/** The name shown for a node (under it on the map, in the Move list), if any. */
export function nodeName(node: NodeView, t: (id: string) => string): string | null {
  if (node.label) return t(node.label)
  if (node.kind?.type === 'npc') return t(node.kind.name)
  if (node.kind?.type === 'exit') return `→ ${t(`instance-${node.kind.to}`)}`
  return null
}
