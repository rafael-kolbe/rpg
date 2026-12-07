import { useVolume } from '../../audio/use-volume.ts'
import { type Bus, VOLUMES } from '../../audio/volume.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Select } from '../../ui/Select.tsx'

/** A bus's volume (music or effects), heard at once and kept in this browser. */
export function VolumeSelect({ bus }: { bus: Bus }) {
  const { t } = useTranslation()
  const [volume, setVolume] = useVolume(bus)
  return (
    <Select
      label={t(`ui-volume-${bus}`)}
      value={volume}
      options={VOLUMES.map((option) => ({
        value: option,
        label: option === '0' ? t('ui-volume-off') : t('ui-volume-percent', { percent: option }),
      }))}
      onChange={setVolume}
      testId={`volume-${bus}`}
    />
  )
}
