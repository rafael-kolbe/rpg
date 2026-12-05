import { useEffect, useState } from 'react'

import { useTranslation } from '../i18n/use-translation.ts'

/** How far down (px) the page must be before the button shows. */
const SHOW_AFTER = 400

/** A button in the corner that scrolls back to the top of a long page. */
export function BackToTop() {
  const { t } = useTranslation()
  const [shown, setShown] = useState(false)
  useEffect(() => {
    const onScroll = () => setShown(window.scrollY > SHOW_AFTER)
    window.addEventListener('scroll', onScroll, { passive: true })
    return () => window.removeEventListener('scroll', onScroll)
  }, [])
  if (!shown) return null
  return (
    <button
      type="button"
      className="wk-top-button"
      onClick={() => window.scrollTo({ top: 0, behavior: 'smooth' })}
      data-testid="wiki-back-to-top"
    >
      ↑ {t('ui-wiki-back-to-top')}
    </button>
  )
}
