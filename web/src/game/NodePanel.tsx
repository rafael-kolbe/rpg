import type { InstanceView } from '../protocol/generated/InstanceView.ts'
import type { NodeId } from '../protocol/generated/NodeId.ts'
import type { NodeView } from '../protocol/generated/NodeView.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { Window } from '../ui/Window.tsx'
import { MoveList } from './MoveList.tsx'
import { nodeAction } from './node-action.ts'

interface Props {
  instance: InstanceView
  node: NodeView | null
  /** The Move list is open instead of the node's actions. */
  moving: boolean
  onInteract: (ambush: boolean) => void
  /** Look around: a party talk or Tauryen's next thought. */
  onLook: () => void
  /** The missions posted here (the Guild). */
  onBoard: () => void
  /** Ambush the monsters of the trails around (no fixed fight here). */
  onAmbush: (() => void) | null
  onStartMove: () => void
  onAim: (node: NodeId) => void
  onWalk: (node: NodeId) => void
  onStopMove: () => void
}

/**
 * Below the map: what the current node offers, as its action button(s), and
 * Move; or, while moving, the list of places one step away.
 */
export function NodePanel(props: Props) {
  const { instance, node, moving, onInteract, onStartMove } = props
  const { t } = useTranslation()
  if (moving && node !== null) {
    return (
      <Window className="node-panel" testId="node-panel">
        <p className="node-panel__hint">{t('ui-move-keys')}</p>
        <MoveList
          instance={instance}
          position={node.id}
          onAim={props.onAim}
          onWalk={props.onWalk}
          onCancel={props.onStopMove}
        />
      </Window>
    )
  }
  const action = nodeAction(node)
  const args = {
    ...Object.fromEntries(Object.entries(action?.args ?? {}).map(([name, id]) => [name, t(id)])),
    ...action?.numbers,
  }
  return (
    <Window className="node-panel" testId="node-panel">
      {node?.kind != null && (
        <p className="node-panel__place" data-testid="place-description">
          {t(`place-${instance.id}-${node.id}`)}
        </p>
      )}
      <p className="node-panel__hint">{t('ui-map-keys')}</p>
      {node?.kind?.type === 'sealed' && <p className="node-panel__sealed">{t('ui-node-sealed')}</p>}
      <div className="node-panel__actions">
        {action !== null && (
          <Button onClick={() => onInteract(false)} testId="interact">
            {t(action.message, args)}
          </Button>
        )}
        {(action?.ambush === true || props.onAmbush !== null) && (
          <Button
            onClick={() => (action?.ambush === true ? onInteract(true) : props.onAmbush?.())}
            testId="ambush"
          >
            {t('ui-node-ambush')}
          </Button>
        )}
        {node?.kind?.type === 'npc' && node.kind.board && (
          <Button onClick={props.onBoard} testId="board">
            {t('ui-node-board')}
          </Button>
        )}
        {node?.kind != null && (
          <Button onClick={props.onLook} testId="look">
            {t('ui-node-look')}
          </Button>
        )}
        <Button onClick={onStartMove} testId="move">
          {t('ui-move')}
        </Button>
      </div>
    </Window>
  )
}
