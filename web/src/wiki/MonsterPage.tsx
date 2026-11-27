import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { DamageTaken } from './DamageTaken.tsx'
import { MonsterBehavior } from './MonsterBehavior.tsx'
import { MonsterInfobox } from './MonsterInfobox.tsx'
import { MonsterLoot } from './MonsterLoot.tsx'

interface Props {
  monster: WikiMonster
  wiki: Wiki
  /** Where the wiki lives, for the way back to the list. */
  base: string
}

/**
 * A monster's own page: the infobox beside, then how each element hurts
 * it, its immunities, abilities, behavior, where it lives and its loot.
 */
export function MonsterPage({ monster, wiki, base }: Props) {
  const { t } = useTranslation()
  const describe = (id: string) => {
    const action = wiki.actions.find((a) => a.id === id)
    return t(`action-${id}.description`, action?.numbers ?? {})
  }
  const immunities = [
    ...monster.immuneTo.map((category) =>
      t('ui-wiki-shrugs-off', { category: t(`ui-wiki-category-${category}`) }),
    ),
    ...monster.statusImmunities.map((status) =>
      t('ui-wiki-status-immune', { status: t(`ui-status-${status}`) }),
    ),
  ]
  return (
    <article className="wiki-page" data-testid={`wiki-page-${monster.id}`}>
      <p>
        <a href={base}>{t('ui-wiki-back')}</a>
      </p>
      <h2>
        {t(monster.name)}
        {monster.boss && <span className="wiki-entry__tag">{t('ui-wiki-boss')}</span>}
      </h2>
      <div className="wiki-page__layout">
        <MonsterInfobox monster={monster} />
        <div className="wiki-page__main">
          <h3>{t('ui-wiki-section-damage')}</h3>
          <p className="wiki-entry__line">{t('ui-wiki-damage-note')}</p>
          <DamageTaken taken={monster.damageTaken} />
          {immunities.length > 0 && (
            <>
              <h3>{t('ui-wiki-section-immunities')}</h3>
              <ul className="wiki-entry__list">
                {immunities.map((text) => (
                  <li key={text}>{text}</li>
                ))}
              </ul>
            </>
          )}
          <h3>{t('ui-wiki-section-abilities')}</h3>
          <ul className="wiki-entry__list">
            {[monster.attack, ...monster.actions].map((id) => (
              <li key={id}>
                <strong>{t(`action-${id}`)}</strong> — {describe(id)}
              </li>
            ))}
          </ul>
          <h3>{t('ui-wiki-section-behavior')}</h3>
          <MonsterBehavior monster={monster} wiki={wiki} />
          <h3>{t('ui-wiki-section-where')}</h3>
          <p className="wiki-entry__line">
            {monster.foundIn.length > 0
              ? monster.foundIn.map((place) => t(`instance-${place}`)).join(', ')
              : t('ui-wiki-nowhere')}
          </p>
          <h3>{t('ui-wiki-section-loot')}</h3>
          <MonsterLoot monster={monster} />
        </div>
      </div>
    </article>
  )
}
