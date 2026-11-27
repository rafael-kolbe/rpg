import { useEffect, useRef, useState } from 'react'

import { BattleScreen } from '../battle/BattleScreen.tsx'
import { useBattle } from '../battle/use-battle.ts'
import type { ClientMessage } from '../protocol/generated/ClientMessage.ts'
import type { TimeMode } from '../protocol/generated/TimeMode.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { DebugPanel } from './DebugPanel.tsx'

/** A sandbox battle start: a named scenario or one put together. */
export type SandboxStart = Extract<ClientMessage, { type: 'start_sandbox' | 'start_custom' }>

interface Props {
  start: SandboxStart
  /** Battle speed from the URL, applied once the battle arrives. */
  speed: number | null
  timeMode: TimeMode
  /** Back to the setup screen; absent for written scenarios. */
  onSetup?: () => void
}

/** A sandbox battle with the debug panel beside it. */
export function SandboxBattle({ start, speed, timeMode, onSetup }: Props) {
  const { t } = useTranslation()
  const [initial] = useState<ClientMessage[]>(() => [{ type: 'set_time_mode', mode: timeMode }])
  const { connection, battle, rejection, error, send, subscribe } = useBattle(start, initial)

  const speedApplied = useRef(false)
  useEffect(() => {
    if (battle === null || speedApplied.current || speed === null) return
    speedApplied.current = true
    send({ type: 'set_speed', percent: speed })
  }, [battle, speed, send])

  const restart = (seed: number | null, auto: boolean) => send({ ...start, seed, auto })

  return (
    <>
      {error !== null && <p className="sandbox__error">{t(`ui-error-${error}`)}</p>}
      {connection === 'closed' && <p className="sandbox__error">{t('ui-battle-disconnected')}</p>}
      {onSetup && (
        <Button onClick={onSetup} testId="setup-again">
          {t('ui-setup-again')}
        </Button>
      )}
      {battle === null ? (
        connection !== 'closed' && <p>{t('ui-battle-connecting')}</p>
      ) : (
        <div className="sandbox__layout">
          <BattleScreen
            battle={battle}
            rejection={rejection}
            send={send}
            subscribe={subscribe}
            outcomeLabel={t('ui-outcome-restart')}
            onOutcome={() => restart(null, false)}
            onTimeMode={(mode) => send({ type: 'set_time_mode', mode })}
          />
          <DebugPanel
            battle={battle}
            auto={start.auto}
            send={send}
            subscribe={subscribe}
            onRestart={restart}
          />
        </div>
      )}
    </>
  )
}
