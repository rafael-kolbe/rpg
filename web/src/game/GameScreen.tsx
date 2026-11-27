import { useMemo, useState } from 'react'

import { BattleScreen } from '../battle/BattleScreen.tsx'
import { useBattle, type Battle } from '../battle/use-battle.ts'
import type { ClientMessage } from '../protocol/generated/ClientMessage.ts'
import type { GameCommand } from '../protocol/generated/GameCommand.ts'
import type { GameMode } from '../protocol/generated/GameMode.ts'
import type { TimeMode } from '../protocol/generated/TimeMode.ts'
import type { NodeId } from '../protocol/generated/NodeId.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { Select } from '../ui/Select.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { useStoredChoice } from '../ui/use-stored-choice.ts'
import { DialogueBox } from './DialogueBox.tsx'
import { InstanceMap } from './InstanceMap.tsx'
import { monstersAround, neighborToward } from './map-nav.ts'
import { nodeAction } from './node-action.ts'
import { NodePanel } from './NodePanel.tsx'
import { PartyWindow } from './PartyWindow.tsx'
import { SceneNotice } from './SceneNotice.tsx'
import { ShopWindow } from './ShopWindow.tsx'
import { WorldMapWindow } from './WorldMapWindow.tsx'
import { BoardWindow } from './BoardWindow.tsx'
import { QuestTracker } from './QuestTracker.tsx'
import './game.css'

const TIME_MODES: readonly TimeMode[] = ['active', 'wait']

type Panel = 'none' | 'party' | 'world'

interface Props {
  mode: GameMode
}

/**
 * The game: the instance map and what happens on it (dialogues, shops,
 * rewards), the party and world map windows, and the battles the game
 * starts.
 */
export function GameScreen({ mode }: Props) {
  const { t } = useTranslation()
  const [timeMode, setTimeMode] = useStoredChoice<TimeMode>('rpg.timeMode', TIME_MODES, 'wait')
  const start = useMemo<ClientMessage>(() => ({ type: 'start_game', mode }), [mode])
  // The stored time mode reaches the server once, before the game starts;
  // later changes are sent as they happen.
  const [initial] = useState<ClientMessage[]>(() => [{ type: 'set_time_mode', mode: timeMode }])
  const socket = useBattle(start, initial)
  const { connection, battle, game, gameError, error, rejection, send, subscribe } = socket
  const [panel, setPanel] = useState<Panel>('none')
  // The Move list (keyboard walking to any neighbor) and the destination
  // under its cursor.
  const [moving, setMoving] = useState(false)
  const [aimed, setAimed] = useState<NodeId | null>(null)
  // The battle whose outcome the player closed; a new battle shows again.
  const [closedBattle, setClosedBattle] = useState<Battle | null>(null)

  const act = (command: GameCommand) => send({ type: 'game', command })
  const scene = game?.scene ?? null
  const showBattle =
    battle !== null &&
    battle.scenario === null &&
    battle !== closedBattle &&
    (scene?.type === 'battle' || battle.state.outcome !== null)
  const here = game?.instance.nodes.find((node) => node.id === game.position) ?? null
  const onMap = scene?.type === 'map' && panel === 'none' && !showBattle
  // A fixed fight here is ambushed itself; elsewhere Ambush looks for the
  // monsters of the trails around.
  const ambush =
    game === null
      ? null
      : nodeAction(here)?.ambush === true
        ? () => act({ type: 'interact', ambush: true })
        : monstersAround(game.instance, game.position)
          ? () => act({ type: 'ambush' })
          : null
  const listing = onMap && moving
  const stopMoving = () => {
    setMoving(false)
    setAimed(null)
  }

  useMenuKeys((key) => {
    if (!game) return false
    switch (key) {
      case 'up':
      case 'down':
      case 'left':
      case 'right': {
        const next = neighborToward(game.instance, game.position, key)
        if (next && next.fog !== 'barrier') act({ type: 'move', node: next.id })
        return true
      }
      case 'confirm':
        act(nodeAction(here) === null ? { type: 'look' } : { type: 'interact', ambush: false })
        return true
      case 'look':
        act({ type: 'look' })
        return true
      case 'board':
        if (here?.kind?.type === 'npc' && here.kind.board) act({ type: 'board' })
        return true
      case 'cancel':
        setPanel('party')
        return true
      case 'memory':
        setPanel('world')
        return true
      case 'next':
        setMoving(true)
        return true
      case 'ambush':
        ambush?.()
        return true
      default:
        return false
    }
  }, onMap && !moving)

  // Tab closes the Move list again; the list itself takes the other keys.
  useMenuKeys((key) => {
    if (key !== 'next') return false
    stopMoving()
    return true
  }, listing)

  // Enter closes a finished battle, like its Continue button.
  useMenuKeys(
    (key) => {
      if (key !== 'confirm' || battle === null) return false
      setClosedBattle(battle)
      return true
    },
    showBattle && battle?.state.outcome !== null,
  )

  // A newer tab took the game over: this one has nothing left to show.
  if (game === null || error === 'opened-elsewhere') {
    return (
      <main className="game">
        {error !== null ? (
          <p className="game__error" data-testid="game-closed">
            {t(`ui-error-${error}`)}
          </p>
        ) : (
          <p>{t(connection === 'closed' ? 'ui-battle-disconnected' : 'ui-battle-connecting')}</p>
        )}
      </main>
    )
  }

  const changeTimeMode = (next: TimeMode) => {
    setTimeMode(next)
    send({ type: 'set_time_mode', mode: next })
  }

  return (
    <main className="game">
      <header className="game__header">
        <h1 className="game__place" data-testid="place">
          {t(`instance-${game.instance.id}`)}
        </h1>
        {game.rank !== null && (
          <span className="rank-badge" data-testid="rank">
            {t(`ui-rank-${game.rank}`)}
          </span>
        )}
        <span className="kalds" data-testid="kalds">
          {t('ui-kalds', { amount: game.kalds })}
        </span>
        <Button onClick={() => setPanel('party')} testId="open-party">
          {t('ui-party-title')}
        </Button>
        <Button onClick={() => setPanel('world')} testId="open-world-map">
          {t('ui-world-map')}
        </Button>
        <Button onClick={() => window.open('/wiki', '_blank', 'noopener')} testId="open-wiki">
          {t('ui-wiki-link')}
        </Button>
        <Select
          label={t('ui-time-mode')}
          value={timeMode}
          options={TIME_MODES.map((option) => ({ value: option, label: t(`ui-time-${option}`) }))}
          onChange={changeTimeMode}
          testId="time-mode"
        />
      </header>
      {connection === 'closed' && <p className="game__error">{t('ui-battle-disconnected')}</p>}
      {/* `busy` only means a key arrived before the screen caught up. */}
      {gameError !== null && gameError !== 'busy' && (
        <p className="game__error" data-testid="game-error">
          {t(`ui-game-error-${gameError}`)}
        </p>
      )}

      {showBattle ? (
        <BattleScreen
          battle={battle}
          rejection={rejection}
          send={send}
          subscribe={subscribe}
          outcomeLabel={t('ui-continue')}
          onOutcome={() => setClosedBattle(battle)}
          onTimeMode={changeTimeMode}
        />
      ) : (
        <div className="game__stage">
          <QuestTracker objective={game.objective} quests={game.quests} />
          <InstanceMap
            instance={game.instance}
            position={game.position}
            aimed={listing ? aimed : null}
            sky={game.sky}
            onMove={(node) => act({ type: 'move', node })}
            onInteract={() => act({ type: 'interact', ambush: false })}
          />
          {scene?.type === 'dialogue' ? (
            <DialogueBox
              dialogue={scene.dialogue}
              line={scene.line}
              speaker={scene.speaker}
              choices={scene.choices}
              onNext={() => act({ type: 'next' })}
              onChoose={(index) => act({ type: 'choose', index })}
            />
          ) : (
            <NodePanel
              instance={game.instance}
              node={here}
              moving={listing}
              onInteract={(ambushing) => act({ type: 'interact', ambush: ambushing })}
              onLook={() => act({ type: 'look' })}
              onBoard={() => act({ type: 'board' })}
              onAmbush={nodeAction(here)?.ambush === true ? null : ambush}
              onStartMove={() => setMoving(true)}
              onAim={setAimed}
              onWalk={(node) => {
                stopMoving()
                act({ type: 'move', node })
              }}
              onStopMove={stopMoving}
            />
          )}
          {scene?.type === 'shop' && (
            <ShopWindow
              goods={scene.goods}
              kalds={game.kalds}
              onBuy={(good) => act({ type: 'buy', good, count: 1 })}
              onSell={(good) => act({ type: 'sell', good, count: 1 })}
              onLeave={() => act({ type: 'next' })}
            />
          )}
          {scene?.type === 'board' && (
            <BoardWindow
              entries={scene.entries}
              onAccept={(quest) => act({ type: 'accept_quest', quest })}
              onClose={() => act({ type: 'next' })}
            />
          )}
          {(scene?.type === 'victory' ||
            scene?.type === 'defeat' ||
            scene?.type === 'game_over' ||
            scene?.type === 'rested' ||
            scene?.type === 'found' ||
            scene?.type === 'notice' ||
            scene?.type === 'thought') && (
            <SceneNotice scene={scene} onContinue={() => act({ type: 'next' })} />
          )}
          {panel === 'party' && (
            <PartyWindow
              party={game.party}
              bag={game.bag}
              inventory={game.inventory}
              tools={game.tools}
              questItems={game.questItems}
              kalds={game.kalds}
              onEquip={(hero, slot, id) => act({ type: 'equip', hero, slot, id })}
              onUse={(item, hero) => act({ type: 'use_item', item, hero })}
              onClose={() => setPanel('none')}
            />
          )}
          {panel === 'world' && (
            <WorldMapWindow regions={game.regions} onClose={() => setPanel('none')} />
          )}
        </div>
      )}
    </main>
  )
}
