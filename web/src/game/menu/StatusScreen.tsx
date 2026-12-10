import type { EquipmentId } from '../../protocol/generated/EquipmentId.ts'
import type { HeroView } from '../../protocol/generated/HeroView.ts'
import type { PieceView } from '../../protocol/generated/PieceView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { HeroCard } from './HeroCard.tsx'
import { HeroSwitch } from './HeroSwitch.tsx'
import { BonusList } from './BonusList.tsx'
import { SIZES, SLOTS } from './slots.ts'
import { wornEffects } from './worn-effects.ts'
import { basisPointsAsPercent } from '../../utils/percent.ts'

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
  ['precision', 'precision'],
  ['evasion', 'evasion'],
] as const

interface Props {
  party: HeroView[]
  hero: number
  pieces: Partial<Record<EquipmentId, PieceView>>
  onSwitch: (hero: number) => void
  onBack: () => void
}

/**
 * Everything about one hero: level and Mastery, the seven attributes, the
 * battle numbers they make with the gear, what it wears and all its gear
 * does (damage by size, bonuses, effects, whole sets), and the technics
 * and spells it can use. Q/E go round the party; Esc goes back.
 */
export function StatusScreen({ party, hero, pieces, onSwitch, onBack }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    onBack()
    return true
  })
  const member = party[hero]
  if (member === undefined) return null
  const effects = wornEffects(member.gear, pieces)
  const anyBonus =
    Object.keys(effects.bonus.stats).length +
      effects.bonus.passives.length +
      effects.bonus.bounties.length >
    0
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
          <div>
            <dt>{t('ui-stat-defense-cut')}</dt>
            <dd>{basisPointsAsPercent(member.stats.defenseCutBp)}</dd>
          </div>
          <div>
            <dt>{t('ui-stat-magic-defense-cut')}</dt>
            <dd>{basisPointsAsPercent(member.stats.magicDefenseCutBp)}</dd>
          </div>
          <div>
            <dt>{t('ui-stat-perfect-dodge')}</dt>
            <dd>{basisPointsAsPercent(member.stats.perfectDodgeBp)}</dd>
          </div>
        </dl>
        <h3>{t('ui-menu-abilities')}</h3>
        <p className="status__actions">
          {member.actions.map((action) => t(`action-${action}`)).join(' · ') ||
            t('ui-party-no-actions')}
        </p>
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
        <h3>{t('ui-menu-gear-effects')}</h3>
        <div className="gear-effects" data-testid="status-gear-effects">
          <p className="menu-screen__hint">{t('ui-menu-size-damage')}</p>
          <dl className="equip-compare equip-compare--sizes">
            {SIZES.map((size, index) => (
              <div key={size}>
                <dt>{t(`ui-size-${size}`)}</dt>
                <dd>{effects.vsSize[index]}%</dd>
              </div>
            ))}
          </dl>
          {effects.accuracy !== null && (
            <dl className="equip-compare">
              <div>
                <dt>{t('ui-wiki-stat-accuracy')}</dt>
                <dd>{effects.accuracy}%</dd>
              </div>
            </dl>
          )}
          {anyBonus ? (
            <BonusList bonus={effects.bonus} />
          ) : (
            <p className="menu-screen__hint">{t('ui-menu-gear-effects-none')}</p>
          )}
        </div>
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
