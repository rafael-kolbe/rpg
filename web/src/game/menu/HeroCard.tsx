import type { HeroView } from '../../protocol/generated/HeroView.ts'
import { StatBar } from '../../battle/StatBar.tsx'
import { Portrait } from '../../avatars/Portrait.tsx'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Gauge } from '../../ui/Gauge.tsx'
import { percentOf } from '../../utils/percent.ts'

/**
 * One growth bar: what it measures on the left, all the experience gathered
 * on the right, the bar filled toward the next level, and on hover how far
 * along it is and how much is still missing.
 */
function Growth({
  label,
  total,
  value,
  max,
  variant,
}: {
  label: string
  total: number
  value: number
  max: number
  variant: 'xp' | 'mastery'
}) {
  const { t } = useTranslation()
  const hint = t('ui-menu-to-go', {
    percent: Math.floor(percentOf(value, max)),
    amount: Math.max(0, max - value),
  })
  return (
    <span className="growth" title={hint}>
      <span className="growth__row">
        <span className="hero-card__label">{label}</span>
        <span className="growth__value">{total}</span>
      </span>
      <Gauge value={value} max={max} variant={variant} />
    </span>
  )
}

/**
 * A hero at a glance, as the menu lists the party: portrait, name and level,
 * HP and MP, and how far the next level and the next Mastery level are.
 */
export function HeroCard({ hero }: { hero: HeroView }) {
  const { t } = useTranslation()
  const name = t(`hero-${hero.hero}`)
  return (
    <span className="hero-card">
      <Portrait nameId={`hero-${hero.hero}`} className="hero-card__portrait" />
      <span className="hero-card__vitals">
        <span className="hero-card__name">
          {name} <small>{t('ui-menu-level', { level: hero.level })}</small>
          {hero.guest && (
            <span className="hero-card__guest" data-testid="guest-badge">
              {t('ui-menu-guest')}
            </span>
          )}
        </span>
        <StatBar label={t('ui-stat-hp')} value={hero.hp} max={hero.maxHp} variant="hp" />
        <StatBar label={t('ui-stat-mp')} value={hero.mp} max={hero.maxMp} variant="mp" />
      </span>
      {/* A guest grows with the story, not with the party's experience. */}
      {!hero.guest && (
        <span className="hero-card__growth">
          <Growth
            label={t('ui-menu-next-level')}
            total={hero.xpTotal}
            value={hero.xp}
            max={hero.xpNext}
            variant="xp"
          />
          <Growth
            label={t('ui-menu-mastery-level', { level: hero.masteryLevel })}
            total={hero.masteryXpTotal}
            value={hero.masteryXp}
            max={hero.masteryXpNext}
            variant="mastery"
          />
        </span>
      )}
    </span>
  )
}
