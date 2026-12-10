import type { PieceView } from '../../protocol/generated/PieceView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { GearEffects } from './GearEffects.tsx'
import { PIECE_STATS, SIZES } from './slots.ts'
import { statValue } from './stat-text.ts'

/**
 * What a piece of equipment is: its slot and level, the classes that wear
 * it, its numbers and, for a
 * weapon, its damage against each size; its effects and set.
 */
export function PieceInfo({ piece }: { piece: PieceView }) {
  const { t } = useTranslation()
  const shown = PIECE_STATS.filter((name) => (piece.stats[name] ?? 0) !== 0)
  return (
    <div className="piece-info" data-testid="piece-info">
      <p className="menu-screen__hint">
        {t(`ui-party-${piece.slot}`)} · {t('ui-menu-level', { level: piece.level })}
      </p>
      <p className="piece-info__classes" data-testid="piece-classes">
        {t('ui-piece-classes', {
          classes: piece.classes.map((id) => t(`class-${id}`)).join(' · '),
        })}
      </p>
      <dl className="equip-compare">
        {shown.map((name) => (
          <div key={name}>
            <dt>{t(`ui-wiki-stat-${name}`)}</dt>
            <dd>{statValue(name, piece.stats[name] ?? 0)}</dd>
          </div>
        ))}
      </dl>
      {piece.vsSize !== null && (
        <>
          <p className="menu-screen__hint">{t('ui-menu-size-damage')}</p>
          <dl className="equip-compare equip-compare--sizes">
            {SIZES.map((size, index) => (
              <div key={size}>
                <dt>{t(`ui-size-${size}`)}</dt>
                <dd>{piece.vsSize?.[index]}%</dd>
              </div>
            ))}
          </dl>
        </>
      )}
      <GearEffects piece={piece} />
    </div>
  )
}
