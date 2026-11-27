import type { InstanceView } from '../protocol/generated/InstanceView.ts'
import type { NodeId } from '../protocol/generated/NodeId.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { MenuList } from '../ui/MenuList.tsx'
import { arrowBetween, walkableFrom } from './map-nav.ts'
import { nodeName } from './node-name.ts'

/** Destinations per row: more than this makes a second row (↑↓). */
const COLUMNS = 4

interface Props {
  instance: InstanceView
  position: NodeId
  /** The destination under the cursor, lit on the map. */
  onAim: (node: NodeId) => void
  onWalk: (node: NodeId) => void
  onCancel: () => void
}

/**
 * Every place one step away, for the keyboard: reaches the ones the arrow
 * keys cannot pick out (a diagonal trail beside a straight one). Arrows move
 * the cursor, Enter walks, Esc closes.
 */
export function MoveList({ instance, position, onAim, onWalk, onCancel }: Props) {
  const { t } = useTranslation()
  const origin = instance.nodes.find((node) => node.id === position)
  const entries = origin
    ? walkableFrom(instance, position).map((node) => ({
        key: node.id,
        label: t('ui-move-target', {
          arrow: arrowBetween(origin, node),
          name: nodeName(node, t) ?? t('ui-move-path'),
        }),
        onSelect: () => onWalk(node.id),
      }))
    : []
  return (
    <MenuList
      entries={entries}
      columns={Math.min(COLUMNS, Math.max(entries.length, 1))}
      keyboard
      onCancel={onCancel}
      onCursor={onAim}
      testId="move-list"
    />
  )
}
