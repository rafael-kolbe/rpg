import type { Attunement } from '../protocol/generated/Attunement.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/** An element and its level ("Wind 2"), in the element's color; Neutral when none. */
export function ElementTag({ element }: { element: Attunement }) {
  const { t } = useTranslation()
  const kind = element.kind ?? 'neutral'
  return (
    <span className={`element--${kind}`}>
      {t('ui-wiki-attunement', { element: t(`ui-element-${kind}`), level: element.level })}
    </span>
  )
}
