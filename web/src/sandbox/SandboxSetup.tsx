import { useState } from 'react'

import type { CustomBattle } from '../protocol/generated/CustomBattle.ts'
import type { MonsterId } from '../protocol/generated/MonsterId.ts'
import type { Opening } from '../protocol/generated/Opening.ts'
import type { SandboxList } from '../protocol/generated/SandboxList.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { Checkbox } from '../ui/Checkbox.tsx'
import { Select } from '../ui/Select.tsx'
import { Window } from '../ui/Window.tsx'

const OPENINGS: Opening[] = ['normal', 'party_ambush', 'enemy_ambush']
const LEVELS = Array.from({ length: 99 }, (_, index) => index + 1)
const BAG_COUNTS = Array.from({ length: 10 }, (_, index) => index)

interface Props {
  sandbox: SandboxList
  battle: CustomBattle
  onChange: (battle: CustomBattle) => void
  onStart: () => void
}

/**
 * Puts a sandbox battle together: which heroes fight and at what level (a
 * guest fights on its own), which monsters (each at its fixed level), the bag
 * and how the battle opens.
 */
export function SandboxSetup({ sandbox, battle, onChange, onStart }: Props) {
  const { t } = useTranslation()
  const [nextMonster, setNextMonster] = useState<MonsterId | null>(sandbox.monsters[0]?.id ?? null)
  const max = sandbox.maxPerSide
  const member = (hero: string) => battle.party.find((m) => m.hero === hero)
  const levelOf = (monster: MonsterId) => sandbox.monsters.find((m) => m.id === monster)?.level

  const toggleHero = (hero: string, on: boolean) =>
    onChange({
      ...battle,
      // Party order follows the hero list, whatever the click order.
      party: on
        ? sandbox.heroes.flatMap((id) =>
            id === hero
              ? [{ hero, level: 1, guest: false }]
              : battle.party.filter((m) => m.hero === id),
          )
        : battle.party.filter((m) => m.hero !== hero),
    })
  const updateHero = (hero: string, change: { level?: number; guest?: boolean }) =>
    onChange({
      ...battle,
      party: battle.party.map((m) => (m.hero === hero ? { ...m, ...change } : m)),
    })

  return (
    <Window className="sandbox-setup" testId="sandbox-setup">
      <h2>{t('ui-setup-title')}</h2>
      <section>
        <h3>{t('ui-setup-party', { count: battle.party.length, max })}</h3>
        {sandbox.heroes.map((hero) => {
          const chosen = member(hero)
          return (
            <div key={hero} className="sandbox-setup__row">
              <Checkbox
                label={t(`hero-${hero}`)}
                checked={chosen !== undefined}
                onChange={(on) => toggleHero(hero, on)}
                testId={`setup-hero-${hero}`}
              />
              {chosen && (
                <>
                  <Select
                    label={t('ui-setup-level')}
                    value={chosen.level}
                    options={LEVELS.map((level) => ({ value: level, label: level }))}
                    onChange={(level) => updateHero(hero, { level })}
                    testId={`setup-level-${hero}`}
                  />
                  <Checkbox
                    label={t('ui-setup-guest')}
                    checked={chosen.guest}
                    onChange={(guest) => updateHero(hero, { guest })}
                  />
                </>
              )}
            </div>
          )
        })}
      </section>
      <section>
        <h3>{t('ui-setup-enemies', { count: battle.enemies.length, max })}</h3>
        <div className="sandbox-setup__row">
          {nextMonster !== null && (
            <Select
              label={t('ui-setup-monster')}
              value={nextMonster}
              options={sandbox.monsters.map(({ id, level }) => ({
                value: id,
                label: t('ui-setup-monster-level', { name: t(`monster-${id}`), level }),
              }))}
              onChange={setNextMonster}
              testId="setup-monster"
            />
          )}
          <Button
            disabled={nextMonster === null || battle.enemies.length >= max}
            onClick={() =>
              nextMonster && onChange({ ...battle, enemies: [...battle.enemies, nextMonster] })
            }
            testId="setup-add-monster"
          >
            {t('ui-setup-add')}
          </Button>
        </div>
        <ul className="sandbox-setup__enemies">
          {battle.enemies.map((monster, index) => (
            // The same monster may come twice: its place tells them apart.
            <li key={`${monster}-${index}`}>
              {t('ui-setup-monster-level', {
                name: t(`monster-${monster}`),
                level: levelOf(monster) ?? '?',
              })}{' '}
              <Button
                onClick={() =>
                  onChange({ ...battle, enemies: battle.enemies.filter((_, i) => i !== index) })
                }
              >
                {t('ui-setup-remove')}
              </Button>
            </li>
          ))}
        </ul>
      </section>
      <section>
        <h3>{t('ui-setup-bag')}</h3>
        <div className="sandbox-setup__row">
          {sandbox.items.map((item) => (
            <Select
              key={item}
              label={t(`item-${item}`)}
              value={battle.inventory[item] ?? 0}
              options={BAG_COUNTS.map((count) => ({ value: count, label: count }))}
              onChange={(count) =>
                onChange({ ...battle, inventory: { ...battle.inventory, [item]: count } })
              }
            />
          ))}
        </div>
      </section>
      <section className="sandbox-setup__row">
        <Select
          label={t('ui-setup-opening')}
          value={battle.opening}
          options={OPENINGS.map((opening) => ({
            value: opening,
            label: t(`ui-setup-opening-${opening}`),
          }))}
          onChange={(opening) => onChange({ ...battle, opening })}
          testId="setup-opening"
        />
        <Button
          disabled={
            battle.party.length === 0 || battle.enemies.length === 0 || battle.party.length > max
          }
          onClick={onStart}
          testId="setup-start"
        >
          {t('ui-setup-start')}
        </Button>
      </section>
    </Window>
  )
}
