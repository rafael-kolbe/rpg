import type { PieceView } from '../../protocol/generated/PieceView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { BonusList } from './BonusList.tsx'

/**
 * What a piece does beyond its numbers: its passives and what it carves
 * from foes, and the set it belongs to with what the whole set gives.
 */
export function GearEffects({
  piece,
}: {
  piece: Pick<PieceView, 'passives' | 'bounties' | 'set'>
}) {
  const { t } = useTranslation()
  const { set } = piece
  const own = piece.passives.length + piece.bounties.length > 0
  if (!own && set === null) return null
  return (
    <div className="gear-effects" data-testid="gear-effects">
      {own && (
        <>
          <p className="menu-screen__hint">{t('ui-gear-effects')}</p>
          <BonusList bonus={{ stats: {}, passives: piece.passives, bounties: piece.bounties }} />
        </>
      )}
      {set !== null && (
        <>
          <p className="menu-screen__hint">{t('ui-gear-set', { name: t(`set-${set.id}`) })}</p>
          <p>{set.pieces.map((other) => t(`equipment-${other}`)).join(' · ')}</p>
          <p className="menu-screen__hint">{t('ui-gear-set-bonus')}</p>
          <BonusList bonus={set} />
        </>
      )}
    </div>
  )
}
