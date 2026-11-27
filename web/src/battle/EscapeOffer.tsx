import type { EscapeState } from '../protocol/generated/EscapeState.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'

/** Battle ticks in a second (a tick is 100 ms). */
const TICKS_PER_SECOND = 10

interface Props {
  escape: EscapeState
  tick: number
  onEscape: () => void
  onStay: () => void
}

/**
 * A foe offers a chance to run: what is said, the seconds left, Run (F) and
 * Stay. The battle keeps going meanwhile; when the time runs out the server
 * closes the offer.
 */
export function EscapeOffer({ escape, tick, onEscape, onStay }: Props) {
  const { t } = useTranslation()
  const seconds = Math.max(0, Math.ceil((escape.untilTick - tick) / TICKS_PER_SECOND))
  return (
    <div className="battle__escape" data-testid="escape-offer">
      <p>{t(escape.message)}</p>
      <p className="battle__escape-time">{t('ui-escape-seconds', { seconds })}</p>
      <div className="battle__escape-actions">
        <Button onClick={onEscape} testId="escape-run">
          {t('ui-escape-run')}
        </Button>
        <Button onClick={onStay} testId="escape-stay">
          {t('ui-escape-stay')}
        </Button>
      </div>
    </div>
  )
}
