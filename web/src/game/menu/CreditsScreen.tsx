import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'

/** Work by others the game uses, credited as its license asks. */
const CREDITS = [
  {
    key: 'game-icons',
    url: 'https://game-icons.net',
    site: 'game-icons.net',
    license: 'CC BY 3.0',
    licenseUrl: 'https://creativecommons.org/licenses/by/3.0/',
  },
  {
    key: 'generaluser-gs',
    url: 'https://www.schristiancollins.com/generaluser.php',
    site: 'schristiancollins.com',
    license: 'GeneralUser GS License v2.0',
    licenseUrl: 'https://github.com/mrbumpy409/GeneralUser-GS/blob/main/documentation/LICENSE.txt',
  },
] as const

/** The credits, opened from Config. Esc goes back. */
export function CreditsScreen({ onBack }: { onBack: () => void }) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    onBack()
    return true
  })
  return (
    <div className="menu-screen menu-screen--config" data-testid="credits-screen">
      <Window className="menu-screen__wide">
        <h2>{t('ui-config-credits')}</h2>
        <ul className="credits">
          {CREDITS.map((credit) => (
            <li key={credit.key} data-testid={`credit-${credit.key}`}>
              <b>{t(`ui-credit-${credit.key}`)}</b>
              <span>
                {t(`ui-credit-${credit.key}.by`)}{' '}
                <a href={credit.url} target="_blank" rel="noreferrer">
                  {credit.site}
                </a>
                {' · '}
                <a href={credit.licenseUrl} target="_blank" rel="noreferrer">
                  {credit.license}
                </a>
              </span>
            </li>
          ))}
        </ul>
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
