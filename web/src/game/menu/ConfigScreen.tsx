import type { TimeMode } from '../../protocol/generated/TimeMode.ts'
import { LanguageSelect } from '../../components/LanguageSelect.tsx'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { Select } from '../../ui/Select.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { VolumeSelect } from './VolumeSelect.tsx'

/** The battle time modes, in the order offered. */
const TIME_MODES: readonly TimeMode[] = ['active', 'wait']

interface Props {
  timeMode: TimeMode
  onTimeMode: (mode: TimeMode) => void
  onCredits: () => void
  onBack: () => void
}

/** Settings: battle time (Active or Wait), the music's and the effects' volume, language and the credits. Esc goes back. */
export function ConfigScreen({ timeMode, onTimeMode, onCredits, onBack }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    onBack()
    return true
  })
  return (
    <div className="menu-screen menu-screen--config" data-testid="config-screen">
      <Window className="menu-screen__wide">
        <h2>{t('ui-menu-config')}</h2>
        <Select
          label={t('ui-time-mode')}
          value={timeMode}
          options={TIME_MODES.map((option) => ({ value: option, label: t(`ui-time-${option}`) }))}
          onChange={onTimeMode}
          testId="time-mode"
        />
        <VolumeSelect bus="music" />
        <VolumeSelect bus="effects" />
        <LanguageSelect />
        <Button onClick={onCredits} testId="config-credits">
          {t('ui-config-credits')}
        </Button>
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
