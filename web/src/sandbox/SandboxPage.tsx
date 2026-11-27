import { useEffect, useState } from 'react'

import { fetchSandbox } from '../api/fetch-sandbox.ts'
import type { CustomBattle } from '../protocol/generated/CustomBattle.ts'
import type { SandboxList } from '../protocol/generated/SandboxList.ts'
import type { TimeMode } from '../protocol/generated/TimeMode.ts'
import { LanguageSelect } from '../components/LanguageSelect.tsx'
import { useTranslation } from '../i18n/use-translation.ts'
import { SandboxBattle, type SandboxStart } from './SandboxBattle.tsx'
import { SandboxSetup } from './SandboxSetup.tsx'

interface Props {
  /** A scenario from the URL; `null` puts a battle together from scratch. */
  scenario: string | null
}

/**
 * URL options: `?seed=42&auto=1&speed=400&level=8&time=active` (`level`
 * sets the heroes of a campaign scenario; Wait is the default time mode).
 */
function readOptions() {
  const params = new URLSearchParams(window.location.search)
  const seed = params.get('seed')
  const level = params.get('level')
  const timeMode: TimeMode = params.get('time') === 'active' ? 'active' : 'wait'
  return {
    seed: seed === null || seed === '' ? null : Number(seed),
    auto: params.get('auto') === '1',
    speed: params.has('speed') ? Number(params.get('speed')) : null,
    level: level === null || level === '' ? null : Number(level),
    timeMode,
  }
}

/** A setup with every item three times over: a bag to test with. */
function blankBattle(sandbox: SandboxList): CustomBattle {
  return {
    party: sandbox.heroes.slice(0, 1).map((hero) => ({ hero, level: 1, guest: false })),
    enemies: sandbox.monsters.slice(0, 1).map((monster) => monster.id),
    inventory: Object.fromEntries(sandbox.items.map((item) => [item, 3])),
    opening: 'normal',
  }
}

/**
 * `/sandbox` and `/sandbox/<scenario>`: a test battle with the debug panel
 * beside it. A campaign scenario (or none) opens the setup screen first, to
 * choose the heroes, their levels and the monsters; a written scenario starts
 * at once.
 */
export function SandboxPage({ scenario }: Props) {
  const { t } = useTranslation()
  const [options] = useState(readOptions)
  const [sandbox, setSandbox] = useState<SandboxList | null>(null)
  const [setup, setSetup] = useState<CustomBattle | null>(null)
  const [start, setStart] = useState<SandboxStart | null>(null)

  useEffect(() => {
    const controller = new AbortController()
    fetchSandbox(controller.signal)
      .then((list) => {
        if (list === null) return
        setSandbox(list)
        const campaign = scenario === null ? blankBattle(list) : list.campaign[scenario]
        if (campaign === undefined && scenario !== null) {
          const { seed, auto, level } = options
          setStart({ type: 'start_sandbox', scenario, seed, auto, level })
          return
        }
        if (campaign === undefined) return
        const level = options.level
        setSetup(
          level === null
            ? campaign
            : {
                ...campaign,
                party: campaign.party.map((m) => (m.guest ? m : { ...m, level })),
              },
        )
      })
      .catch(() => {
        // Aborted on unmount: nothing to update.
      })
    return () => controller.abort()
  }, [scenario, options])

  const custom = setup !== null
  return (
    <main className="sandbox">
      <header className="sandbox__header">
        <h1>
          {t('ui-sandbox-title')} · {scenario ?? t('ui-setup-title')}
        </h1>
        <LanguageSelect />
      </header>
      {start !== null ? (
        <SandboxBattle
          start={start}
          speed={options.speed}
          timeMode={options.timeMode}
          onSetup={custom ? () => setStart(null) : undefined}
        />
      ) : sandbox !== null && setup !== null ? (
        <SandboxSetup
          sandbox={sandbox}
          battle={setup}
          onChange={setSetup}
          onStart={() =>
            setStart({
              type: 'start_custom',
              battle: setup,
              seed: options.seed,
              auto: options.auto,
            })
          }
        />
      ) : (
        <p>{t('ui-battle-connecting')}</p>
      )}
    </main>
  )
}
