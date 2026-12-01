import type { HeroView } from '../../protocol/generated/HeroView.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'

interface Props {
  party: HeroView[]
  index: number
  onSwitch: (index: number) => void
}

/**
 * The hero a menu screen is about, with ◀ ▶ (and Q/E, PageUp/PageDown) to go
 * round the party in order without leaving the screen.
 */
export function HeroSwitch({ party, index, onSwitch }: Props) {
  const { t } = useTranslation()
  const step = (by: number) => onSwitch((index + by + party.length) % party.length)
  useMenuKeys((key) => {
    if (key === 'hero-prev') step(-1)
    else if (key === 'hero-next') step(1)
    else return false
    return true
  }, party.length > 1)
  const hero = party[index]
  if (hero === undefined) return null
  return (
    <div className="hero-switch">
      <Button onClick={() => step(-1)} disabled={party.length < 2} testId="hero-prev">
        ◀
      </Button>
      <span className="hero-switch__name" data-testid="hero-switch-name">
        {t(`hero-${hero.hero}`)}
      </span>
      <Button onClick={() => step(1)} disabled={party.length < 2} testId="hero-next">
        ▶
      </Button>
      <span className="hero-switch__hint">{t('ui-menu-switch-hint')}</span>
    </div>
  )
}
