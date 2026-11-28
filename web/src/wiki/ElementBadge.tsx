import type { Element } from '../protocol/generated/Element.ts'
import { useTranslation } from '../i18n/use-translation.ts'

interface Props {
  /** The element; `null` for Neutral. */
  element: Element | null
  /** Its level, written after the name. */
  level?: number
}

/** An element as a colored badge ("Wind 2"); readable on a light page. */
export function ElementBadge({ element, level }: Props) {
  const { t } = useTranslation()
  const kind = element ?? 'neutral'
  const name = t(`ui-element-${kind}`)
  return (
    <span className={`wk-badge wk-badge--${kind}`}>
      {level === undefined ? name : t('ui-wiki-attunement', { element: name, level })}
    </span>
  )
}
