import type { Attributes } from '../protocol/generated/Attributes.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/** The seven attributes, in the game's order. */
const ATTRIBUTES = [
  'strength',
  'dexterity',
  'agility',
  'vitality',
  'magic',
  'spirit',
  'luck',
] as const

interface Props {
  attributes: Attributes
  /** The least each can be: what the class gives on its own. */
  base: Attributes
  points: number
  pointsLeft: number
  onChange: (attributes: Attributes) => void
}

/**
 * The attributes placed by hand: each between the class's own and 255, and
 * the points the level gives still to place (the server prices them).
 */
export function AttributeEditor({ attributes, base, points, pointsLeft, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <div className="wk-calc__attributes">
      {ATTRIBUTES.map((name) => (
        <label key={name}>
          <span>{t(`ui-wiki-stat-${name}`)}</span>
          <input
            type="number"
            min={base[name]}
            max={255}
            value={attributes[name]}
            onChange={(event) => {
              const value = Math.min(255, Math.max(base[name], Number(event.target.value) || 0))
              onChange({ ...attributes, [name]: value })
            }}
            data-testid={`calc-attribute-${name}`}
          />
        </label>
      ))}
      <p className={pointsLeft < 0 ? 'wk-calc__over' : 'wk-muted'} data-testid="calc-points-left">
        {t('ui-calc-points-left', { left: pointsLeft, points })}
      </p>
    </div>
  )
}
