import type { CSSProperties } from 'react'

import type { MapSquareView } from '../protocol/generated/MapSquareView.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { Window } from '../ui/Window.tsx'
import { classNames } from '../utils/class-names.ts'

interface Props {
  squares: MapSquareView[]
  onClose: () => void
}

/**
 * The world map: a grid of squares, one per place above ground, in the
 * color of its terrain and named once explored (its region under the name,
 * when that differs); the rest is fog. The
 * player's square is outlined.
 */
export function WorldMapWindow({ squares, onClose }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'cancel' && key !== 'memory' && key !== 'confirm') return false
    onClose()
    return true
  })
  const columns = Math.max(0, ...squares.map(({ cell }) => cell[0])) + 1
  return (
    <Window className="game-window world-map" testId="world-map">
      <h2>{t('ui-world-map')}</h2>
      <div className="world-map__grid" style={{ '--columns': columns } as CSSProperties}>
        {squares.map(({ cell: [column, row], place }) => (
          <div
            key={`${column}-${row}`}
            className={classNames(
              'world-map__square',
              place === null ? 'world-map__square--fog' : `world-map__square--${place.terrain}`,
              place?.current && 'world-map__square--current',
            )}
            style={{ gridColumn: column + 1, gridRow: row + 1 }}
            data-testid={place === null ? undefined : `world-map-${place.instance}`}
          >
            {place !== null && (
              <>
                <span className="world-map__name">{t(`instance-${place.instance}`)}</span>
                {t(`region-${place.region}`) !== t(`instance-${place.instance}`) && (
                  <span className="world-map__region">{t(`region-${place.region}`)}</span>
                )}
              </>
            )}
          </div>
        ))}
      </div>
      <Button onClick={onClose}>{t('ui-close')}</Button>
    </Window>
  )
}
