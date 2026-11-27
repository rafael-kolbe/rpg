import type { LineState } from '../protocol/generated/LineState.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { Window } from '../ui/Window.tsx'

interface Props {
  line: LineState
  /** Fluent message id of the speaker's name. */
  speaker: string
  onContinue: () => void
}

/**
 * A line said in battle (Rain warning that only mana hurts the Water
 * Elemental): time stands still until the player reads it and goes on
 * (Z, Enter or a click).
 */
export function BattleLine({ line, speaker, onContinue }: Props) {
  const { t } = useTranslation()
  return (
    <div className="battle__line" data-testid="battle-line" onClick={onContinue}>
      <Window className="battle__line-window">
        <p className="battle__line-speaker">{t(speaker)}</p>
        <p>{t(line.message)}</p>
        <Button onClick={onContinue} testId="battle-line-continue">
          {t('ui-continue')}
        </Button>
      </Window>
    </div>
  )
}
