import { useTranslation } from '../i18n/use-translation.ts'

const LEVELS = [1, 2, 3, 4] as const

/** Picks the element level of the targets a table shows, 1 to 4. */
export function LevelPicker({
  level,
  onChange,
}: {
  level: number
  onChange: (level: number) => void
}) {
  const { t } = useTranslation()
  return (
    <div className="wk-levels" role="group" aria-label={t('ui-wiki-defense-level')}>
      <span>{t('ui-wiki-defense-level')}</span>
      {LEVELS.map((value) => (
        <button
          key={value}
          type="button"
          aria-pressed={value === level}
          className={value === level ? 'wk-levels__on' : undefined}
          onClick={() => onChange(value)}
          data-testid={`wiki-level-${value}`}
        >
          {value}
        </button>
      ))}
    </div>
  )
}
