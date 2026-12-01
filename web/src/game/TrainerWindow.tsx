import type { HeroView } from '../protocol/generated/HeroView.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { Window } from '../ui/Window.tsx'

interface Props {
  /** Party indices of the heroes of the trainer's classes. */
  heroes: number[]
  party: HeroView[]
  kalds: number
  resetPrice: number
  onReset: (hero: number) => void
  onLeave: () => void
}

/**
 * A class trainer: resets the Mastery Tree of a hero of its classes, for
 * kalds (every point comes back). Esc leaves.
 */
export function TrainerWindow({ heroes, party, kalds, resetPrice, onReset, onLeave }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key === 'cancel') {
      onLeave()
      return true
    }
    return false
  })
  return (
    <Window className="game-window trainer" testId="trainer">
      <div className="game-window__head">
        <h2>{t('ui-trainer-title')}</h2>
        <span className="kalds">{t('ui-kalds', { amount: kalds })}</span>
        <Button onClick={onLeave} testId="trainer-leave">
          {t('ui-close')}
        </Button>
      </div>
      {heroes.length === 0 && <p className="game-window__empty">{t('ui-trainer-nobody')}</p>}
      <ul className="trainer__heroes">
        {heroes.map((index) => {
          const hero = party[index]
          if (hero === undefined) return null
          return (
            <li key={hero.hero}>
              <span>
                {t(`hero-${hero.hero}`)}{' '}
                <small>{t('ui-trainer-spent', { points: hero.masteryPointsSpent })}</small>
              </span>
              <Button
                onClick={() => onReset(index)}
                disabled={resetPrice > kalds || hero.masteryPointsSpent === 0}
                testId={`trainer-reset-${hero.hero}`}
              >
                {t('ui-trainer-reset', { price: resetPrice })}
              </Button>
            </li>
          )
        })}
      </ul>
    </Window>
  )
}
