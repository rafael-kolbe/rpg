import { useEffect, useRef, useState, type CSSProperties } from 'react'

import type { ActionInfo } from '../protocol/generated/ActionInfo.ts'
import type { BattleState } from '../protocol/generated/BattleState.ts'
import type { ClientMessage } from '../protocol/generated/ClientMessage.ts'
import type { CombatantId } from '../protocol/generated/CombatantId.ts'
import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import type { CommandKind } from '../protocol/generated/CommandKind.ts'
import type { RejectReason } from '../protocol/generated/RejectReason.ts'
import type { TimeMode } from '../protocol/generated/TimeMode.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { playSound, preloadSounds } from '../audio/sounds.ts'
import { Button } from '../ui/Button.tsx'
import { useStoredToggle } from '../ui/use-stored-toggle.ts'
import { useMenuKeys, type MenuKey } from '../ui/use-menu-keys.ts'
import { wrapIndex } from '../utils/wrap-index.ts'
import { cardScale, cellOf } from './formation.ts'
import { CombatantView } from './CombatantView.tsx'
import { BattleLine } from './BattleLine.tsx'
import { EscapeOffer } from './EscapeOffer.tsx'
import { repeatCommand } from './action-memory.ts'
import { soundsOf } from './battle-sounds.ts'
import { CommandMenu, type MenuLevel, type PendingCommand } from './CommandMenu.tsx'
import { actionIdOf, sameCommand } from './commands.ts'
import { effectsOf, schedule, type Popup, type Strike } from './popups.ts'
import { previewText } from './preview-text.ts'
import { moveTarget } from './target-cursor.ts'
import { canTarget, needsTarget } from './targeting.ts'
import { intentMessage, targetLines } from './intents.ts'
import { TargetLines } from './TargetLines.tsx'
import { SkyOverlay } from '../ui/SkyOverlay.tsx'
import type { Sky } from '../protocol/generated/Sky.ts'
import { useActionMemory } from './use-action-memory.ts'
import type { Battle, BattleSocket } from './use-battle.ts'
import './battle.css'

/**
 * Up to this many on a side stand on three rows only (`formation.ts`): they
 * spread over the field's height, so a card's intent and statuses never
 * reach the one below.
 */
const SPREAD_OUT = 3

/** How long an ambush is announced at the start of a battle (3 s). */
const AMBUSH_BANNER_TICKS = 30

/** How long a strike animation stays on screen. */
const STRIKE_MS = 1200
/** How long a line in battle shows before a key can close it. */
const LINE_READ_MS = 300

interface Props {
  battle: Battle
  rejection: RejectReason | null
  send: (message: ClientMessage) => void
  subscribe: BattleSocket['subscribe']
  /** The button under the outcome: restart (sandbox), continue (game). */
  outcomeLabel: string
  onOutcome: () => void
  /** T switches between Active and Wait; the owner keeps the choice. */
  onTimeMode: (mode: TimeMode) => void
  /** The sky over the place the battle is in: rain falls over the field. */
  sky?: Sky
}

/** A hero the player commands, standing, its gauge still charging. */
function charging(c: CombatantState): boolean {
  return c.playerControlled && c.hp > 0 && !c.fled && c.turn === 'charging'
}

/**
 * The battle screen: party left, enemies right, each with its bars under
 * the avatar; the command panel at the bottom. A hero's command is chosen
 * any time while its gauge charges and runs when it fills; C takes one back
 * (press once to pick the hero, again to confirm). When the place's sky
 * rains, rain (and a rainy night's dark) falls over the field as over the map.
 */
export function BattleScreen({
  battle,
  rejection,
  send,
  subscribe,
  outcomeLabel,
  onOutcome,
  onTimeMode,
  sky = 'clear',
}: Props) {
  const { t } = useTranslation()
  const { state, catalog } = battle
  const [selected, setSelected] = useState<CombatantId | null>(null)
  const [menu, setMenu] = useState<{ actor: CombatantId; level: MenuLevel } | null>(null)
  const [pending, setPending] = useState<
    (PendingCommand & { actor: CombatantId; cursor: CombatantId | null }) | null
  >(null)
  const [withdrawPick, setWithdrawPick] = useState<CombatantId | null>(null)
  // The hero just commanded, and the state it was sent from: until the
  // server's answer replaces that state, the menu must not serve it again.
  const [sent, setSent] = useState<{ actor: CombatantId; from: BattleState } | null>(null)
  const [popups, setPopups] = useState<Popup[]>([])
  const [strikes, setStrikes] = useState<Strike[]>([])
  // Per combatant, when its last popup leaves: words wait for it.
  const popupsFreeAt = useRef(new Map<CombatantId, number>())
  const lineShown = useRef({ at: 0, answered: false })
  const memory = useActionMemory()
  const [soundOn, toggleSound] = useStoredToggle('rpg.sound', true)

  const party = state.combatants.filter((c) => c.side === 'party')
  const enemies = state.combatants.filter((c) => c.side === 'enemies')
  const over = state.outcome !== null
  // Heroes still to command, in party order; the menu serves the first
  // unless Tab picked another.
  const unanswered = (c: CombatantState) => sent?.from === state && sent.actor === c.id
  const awaiting = over
    ? []
    : party.filter((c) => charging(c) && c.intent === null && !unanswered(c))
  const actor = awaiting.find((c) => c.id === selected) ?? awaiting[0] ?? null
  // The hero on the menu keeps it until commanded or Tab: another hero whose
  // gauge fills meanwhile waits its turn instead of taking the menu over.
  if (actor !== null && actor.id !== selected) setSelected(actor.id)
  // Commands that can still be taken back: given, gauge not yet full. The
  // cancel mode ends by itself once the picked one runs.
  const withdrawable = over ? [] : party.filter((c) => charging(c) && c.intent !== null)
  const withdrawing = withdrawable.find((c) => c.id === withdrawPick) ?? null

  // Menu state belongs to one actor; a stale actor means a fresh root menu.
  const level = menu && actor && menu.actor === actor.id ? menu.level : 'root'
  const current = pending && actor && pending.actor === actor.id ? pending : null
  const remembered = actor !== null ? memory.recall(actor.id) : null

  // The keyboard cursor falls back to the first valid target when its own
  // target stops being valid (knocked out, revived).
  const targets =
    current !== null && actor !== null
      ? state.combatants.filter((c) => canTarget(current.action, actor, c))
      : []
  const cursor = targets.find((c) => c.id === current?.cursor) ?? targets[0] ?? null

  /** Each valid target where it stands on screen: the party's columns read
   * A, B, C from the left edge, the enemies' C, B, A after them. */
  const targetSpots = () =>
    targets.map((c) => {
      const side = c.side === 'party' ? party : enemies
      const { column, row } = cellOf(side.length, side.indexOf(c))
      const x = c.side === 'party' ? column : 3 + (2 - column)
      return { target: c.id, x, y: row }
    })

  // While aiming, the server says what the command would do to the target
  // under the cursor; its answer shows over that target.
  const aim =
    current !== null && actor !== null && cursor !== null
      ? JSON.stringify({ actor: actor.id, command: current.kind, target: cursor.id })
      : null
  useEffect(preloadSounds, [])
  useEffect(() => {
    if (aim === null) return
    const {
      actor: aimer,
      command: kind,
      target,
    } = JSON.parse(aim) as {
      actor: CombatantId
      command: CommandKind
      target: CombatantId
    }
    send({ type: 'preview', actor: aimer, command: kind, target })
  }, [aim, send])
  const answer = battle.preview
  const previews =
    answer !== null &&
    aim === JSON.stringify({ actor: answer.actor, command: answer.command, target: answer.target })
      ? answer.previews
      : []

  useEffect(() => {
    const timers = new Set<number>()
    const later = (ms: number, run: () => void) => {
      const timer = window.setTimeout(() => {
        timers.delete(timer)
        run()
      }, ms)
      timers.add(timer)
    }
    const unsubscribe = subscribe((batch) => {
      if (batch.events.some((e) => e.type === 'line_said')) {
        lineShown.current = { at: performance.now(), answered: false }
      }
      if (soundOn) for (const name of soundsOf(batch.events, catalog)) playSound(name)
      // A command that ran (or a hero who fell) can no longer be taken back.
      const gone = new Set(
        batch.events.flatMap((e) =>
          e.type === 'action_queued' ? [e.actor] : e.type === 'knocked_out' ? [e.combatant] : [],
        ),
      )
      if (gone.size > 0) setWithdrawPick((pick) => (pick !== null && gone.has(pick) ? null : pick))
      const effects = effectsOf(batch.id, batch.events, catalog)
      for (const { popup, delay, lasts } of schedule(
        effects.popups,
        performance.now(),
        popupsFreeAt.current,
      )) {
        later(delay, () => setPopups((existing) => [...existing, popup]))
        later(delay + lasts, () =>
          setPopups((existing) => existing.filter((p) => p.key !== popup.key)),
        )
      }
      if (effects.strikes.length === 0) return
      const strikeKeys = new Set(effects.strikes.map((s) => s.key))
      setStrikes((existing) => [...existing, ...effects.strikes])
      later(STRIKE_MS, () =>
        setStrikes((existing) => existing.filter((s) => !strikeKeys.has(s.key))),
      )
    })
    return () => {
      unsubscribe()
      for (const timer of timers) window.clearTimeout(timer)
    }
  }, [subscribe, catalog, soundOn])

  // A key already on its way when the line comes up is not a read; and the
  // line is answered once.
  const continueAfterLine = () => {
    const shown = lineShown.current
    if (shown.answered || performance.now() - shown.at < LINE_READ_MS) return
    shown.answered = true
    send({ type: 'continue_after_line' })
  }

  const command = (kind: CommandKind, target: CombatantId | null) => {
    if (actor === null) return
    send({ type: 'command', command: { actor: actor.id, kind, target } })
    setSent({ actor: actor.id, from: state })
    memory.remember(actor.id, { kind, target })
    setMenu(null)
    setPending(null)
    // The next hero still to command comes up first.
    setSelected(null)
  }

  const choose = (kind: CommandKind, action: ActionInfo | null) => {
    if (actor === null) return
    const id = actionIdOf(kind, actor, catalog)
    if (action !== null && id !== undefined && needsTarget(action)) {
      // The remembered target first; then healing and buffs start on the
      // actor itself, attacks on the first enemy.
      const self = canTarget(action, actor, actor) ? actor.id : null
      const start =
        remembered !== null && sameCommand(remembered.kind, kind) ? remembered.target : self
      setPending({ actor: actor.id, kind, action, id, cursor: start })
    } else {
      command(kind, null)
    }
  }

  /** The cancel key: picks whose command to take back, then takes it back. */
  const withdrawKey = () => {
    if (withdrawing !== null) {
      send({ type: 'withdraw', actor: withdrawing.id })
      setWithdrawPick(null)
      return
    }
    const first = withdrawable.find((c) => c.id === actor?.id) ?? withdrawable[0]
    if (first) setWithdrawPick(first.id)
  }

  const onWithdrawKey = (key: MenuKey): boolean => {
    if (withdrawing === null) return false
    const step = key === 'next' || key === 'down' || key === 'right' ? 1 : -1
    switch (key) {
      case 'next':
      case 'up':
      case 'down':
      case 'left':
      case 'right': {
        const index = withdrawable.findIndex((c) => c.id === withdrawing.id)
        setWithdrawPick(withdrawable[wrapIndex(index + step, withdrawable.length)]?.id ?? null)
        return true
      }
      case 'cancel':
        setWithdrawPick(null)
        return true
      default:
        // Confirming goes through the cancel key only.
        return key === 'confirm' || key === 'confirm-held'
    }
  }

  const onKey = (key: MenuKey): boolean => {
    if (key === 'memory') {
      memory.toggle()
      return true
    }
    // A line said in battle holds every key until it is read.
    if (state.line !== null) {
      if (key === 'confirm') continueAfterLine()
      return true
    }
    if (key === 'escape' && state.escape !== null) {
      send({ type: 'escape' })
      return true
    }
    if (key === 'time') {
      onTimeMode(state.timeMode === 'active' ? 'wait' : 'active')
      return true
    }
    if (key === 'withdraw') {
      withdrawKey()
      return true
    }
    if (onWithdrawKey(key)) return true
    if (actor === null) return false
    // Holding confirm sends the hero's last command again, target included.
    if (key === 'confirm-held') {
      const again = remembered && repeatCommand(remembered, actor, state, catalog)
      if (!again) return false
      command(again.kind, again.target)
      return true
    }
    if (key === 'next') {
      const index = awaiting.findIndex((c) => c.id === actor.id)
      setSelected(awaiting[wrapIndex(index + 1, awaiting.length)]?.id ?? null)
      setPending(null)
      return true
    }
    if (current === null) return false
    // Back works even when no one can be aimed at (a melee blow on a lone
    // flying foe): the only way out would be the mouse.
    if (key === 'cancel') {
      setPending(null)
      return true
    }
    if (cursor === null) return key === 'confirm'
    switch (key) {
      case 'up':
      case 'down':
      case 'left':
      case 'right': {
        const next = moveTarget(targetSpots(), cursor.id, key)
        setPending({ ...current, actor: actor.id, cursor: next })
        return true
      }
      case 'confirm':
        command(current.kind, cursor.id)
        return true
      default:
        return false
    }
  }
  useMenuKeys(onKey, !over)

  const previewOf = (id: CombatantId) => {
    const found = previews.find((p) => p.target === id)
    return found ? previewText(t, found.preview) : null
  }

  // The party keeps the left side and the enemies the right; columns read
  // A, B, C | C, B, A across the field.
  const view = (combatant: CombatantState, index: number, side: CombatantState[]) => {
    const { column, row } = cellOf(side.length, index)
    const style = { '--column': column, '--row': row } as CSSProperties
    return (
      <div
        key={combatant.id}
        className="battle__slot"
        style={style}
        data-rows={side.length <= SPREAD_OUT ? 'few' : 'many'}
      >
        <CombatantView
          combatant={combatant}
          popups={popups.filter((p) => p.target === combatant.id)}
          strikes={strikes.filter((s) => s.target === combatant.id)}
          targetable={targets.includes(combatant)}
          cursor={cursor === combatant || withdrawing === combatant}
          choosing={actor === combatant && withdrawing === null}
          intent={!over && combatant.intent ? t(intentMessage(combatant.intent)) : null}
          preview={previewOf(combatant.id)}
          onTarget={() => current && command(current.kind, combatant.id)}
        />
      </div>
    )
  }

  const fieldStyle = {
    '--scale': cardScale(Math.max(party.length, enemies.length)),
  } as CSSProperties

  return (
    <div className="battle">
      <div className="battle__field" style={fieldStyle}>
        <TargetLines lines={over ? [] : targetLines(state.combatants)} />
        <div className="battle__side battle__side--party">{party.map(view)}</div>
        <div className="battle__side battle__side--enemies">{enemies.map(view)}</div>
        {sky !== 'clear' && (
          <svg className="battle__weather" aria-hidden="true">
            <SkyOverlay sky={sky} />
          </svg>
        )}
        {!over && state.opening !== 'normal' && state.tick < AMBUSH_BANNER_TICKS && (
          <p className={`battle__banner battle__banner--${state.opening}`} data-testid="ambush">
            {t(`ui-opening-${state.opening}`)}
          </p>
        )}
        {!over && state.line !== null && (
          <BattleLine
            line={state.line}
            speaker={
              state.combatants.find((c) => c.id === state.line?.speaker)?.name ?? 'hero-tauryen'
            }
            onContinue={continueAfterLine}
          />
        )}
        {!over && state.escape !== null && (
          <EscapeOffer
            escape={state.escape}
            onEscape={() => send({ type: 'escape' })}
            onStay={() => send({ type: 'stay' })}
          />
        )}
        {over && (
          <div className="battle__outcome" data-testid="outcome">
            <p>{t(`ui-outcome-${state.outcome}`)}</p>
            <Button onClick={onOutcome} testId="outcome-continue">
              {outcomeLabel}
            </Button>
          </div>
        )}
      </div>
      {rejection !== null && <p className="battle__notice">{t(`ui-reject-${rejection}`)}</p>}
      <div className="battle__hud">
        <CommandMenu
          actor={withdrawing === null ? actor : null}
          withdrawing={withdrawing}
          state={state}
          catalog={catalog}
          level={level}
          pending={current}
          listening={state.line === null}
          remembered={remembered}
          onLevel={(next) => actor && setMenu({ actor: actor.id, level: next })}
          onChoose={choose}
          onCancel={() => setPending(null)}
        />
      </div>
      <div className="battle__options">
        <Button onClick={memory.toggle} pressed={memory.enabled} testId="action-memory">
          {t('ui-battle-memory', { state: memory.enabled ? 'on' : 'off' })}
        </Button>
        <Button onClick={toggleSound} pressed={soundOn} testId="sound">
          {t('ui-battle-sound', { state: soundOn ? 'on' : 'off' })}
        </Button>
        <p className="battle__keys">{t('ui-battle-keys')}</p>
      </div>
    </div>
  )
}
