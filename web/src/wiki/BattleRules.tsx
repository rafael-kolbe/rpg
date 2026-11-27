import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Window } from '../ui/Window.tsx'

interface Props {
  wiki: Wiki
}

const TIERS = [1, 2, 3] as const

/**
 * The wiki's battle rules: the elemental table (each tier, what beats what,
 * the pairs, how levels count) and every status. Never locked.
 */
export function BattleRules({ wiki }: Props) {
  const { t } = useTranslation()
  const name = (element: string) => t(`ui-element-${element}`)
  return (
    <>
      <Window className="wiki-entry" testId="wiki-elements">
        <h3>{t('ui-wiki-elements')}</h3>
        {TIERS.map((tier) => (
          <div key={tier}>
            <h4>{t('ui-wiki-tier', { tier })}</h4>
            <ul className="wiki-entry__list">
              {wiki.elements
                .filter((e) => e.tier === tier)
                .map((e) => (
                  <li key={e.element} data-testid={`wiki-element-${e.element}`}>
                    <strong className={`element--${e.element}`}>{name(e.element)}</strong>
                    {e.beats !== null && ` — ${t('ui-wiki-beats', { element: name(e.beats) })}`}
                    {e.pair !== null && ` — ${t('ui-wiki-pair', { element: name(e.pair) })}`}
                    {(tier === 3 || e.element === 'ghost') &&
                      ` — ${t(`ui-wiki-element-about-${e.element}`)}`}
                  </li>
                ))}
            </ul>
          </div>
        ))}
        <h4>{t('ui-wiki-element-rules')}</h4>
        <ul className="wiki-entry__list">
          {['levels', 'relations', 'tiers', 'same', 'neutral'].map((rule) => (
            <li key={rule}>{t(`ui-wiki-element-rule-${rule}`)}</li>
          ))}
        </ul>
      </Window>
      {wiki.statuses.map((status) => (
        <Window key={status} className="wiki-entry" testId={`wiki-status-${status}`}>
          <h3>{t(`ui-status-${status}`)}</h3>
          <p>{t(`ui-wiki-status-about-${status}`)}</p>
        </Window>
      ))}
    </>
  )
}
