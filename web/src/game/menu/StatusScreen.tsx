import type { HeroView } from '../../protocol/generated/HeroView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { HeroCard } from './HeroCard.tsx'
import { HeroSwitch } from './HeroSwitch.tsx'
import { SLOTS } from './slots.ts'

const ATTRIBUTES = [
  'strength',
  'dexterity',
  'agility',
  'vitality',
  'magic',
  'spirit',
  'luck',
] as const

const BATTLE_STATS = [
  ['attack', 'attack'],
  ['defense', 'defense'],
  ['magic-attack', 'magicAttack'],
  ['magic-defense', 'magicDefense'],
] as const

interface Props {
  party: HeroView[]
  hero: number
  onSwitch: (hero: number) => void
  onBack: () => void
}

/**
 * Everything about one hero: level and Mastery, the seven attributes, the
 * battle numbers they make with the gear, what it wears and the technics
 * and spells it can use. Q/E go round the party; Esc goes back.
 */
export function StatusScreen({ party, hero, onSwitch, onBack }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    onBack()
    return true
  })
  const member = party[hero]
  if (member === undefined) return null
  return (
    <div className="menu-screen menu-screen--status" data-testid="status-screen">
      <Window className="menu-screen__head">
        <HeroSwitch party={party} index={hero} onSwitch={onSwitch} />
      </Window>
      <Window className="menu-screen__side">
        <HeroCard hero={member} />
        <dl className="status__numbers status__class">
          <div>
            <dt>{t('ui-menu-class')}</dt>
            <dd>{t(`class-${member.class}`)}</dd>
          </div>
        </dl>
        <h3>{t('ui-menu-attributes')}</h3>
        <dl className="status__numbers">
          {ATTRIBUTES.map((name) => (
            <div key={name}>
              <dt>{t(`ui-wiki-stat-${name}`)}</dt>
              <dd>{member.attributes[name]}</dd>
            </div>
          ))}
        </dl>
        <h3>{t('ui-menu-battle-stats')}</h3>
        <dl className="status__numbers">
          {BATTLE_STATS.map(([label, field]) => (
            <div key={label}>
              <dt>{t(`ui-stat-${label}`)}</dt>
              <dd>{member.stats[field]}</dd>
            </div>
          ))}
        </dl>
      </Window>
      <Window className="menu-screen__main">
        <h3>{t('ui-menu-gear')}</h3>
        <dl className="status__gear">
          {SLOTS.map((slot) => {
            const id = member.gear[slot]
            return (
              <div key={slot}>
                <dt>{t(`ui-party-${slot}`)}</dt>
                <dd>{id === undefined ? t('ui-party-none') : t(`equipment-${id}`)}</dd>
              </div>
            )
          })}
        </dl>
        <h3>{t('ui-menu-abilities')}</h3>
        <p className="status__actions">
          {member.actions.map((action) => t(`action-${action}`)).join(' · ') ||
            t('ui-party-no-actions')}
        </p>
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
