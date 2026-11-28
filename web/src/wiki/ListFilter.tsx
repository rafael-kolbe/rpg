import { useTranslation } from '../i18n/use-translation.ts'

/** The filter box over a list: narrows it to what matches the text. */
export function ListFilter({
  value,
  onChange,
}: {
  value: string
  onChange: (text: string) => void
}) {
  const { t } = useTranslation()
  return (
    <input
      className="wk-filter"
      value={value}
      onChange={(event) => onChange(event.target.value)}
      placeholder={t('ui-wiki-filter')}
      aria-label={t('ui-wiki-filter')}
      data-testid="wiki-filter"
    />
  )
}
