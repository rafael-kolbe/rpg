import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiLevelOption } from '../protocol/generated/WikiLevelOption.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { TreeDiagram } from './TreeDiagram.tsx'
import { wikiHref } from './wiki-route.ts'

/** A class's page: its Mastery Tree drawn, then every skill level by level. */
export function ClassPage({ id, wiki, whole }: { id: string; wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const tree = wiki.classes.find((c) => c.id === id)
  if (tree === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const name = t(`class-${id}`)
  return (
    <article data-testid={`wiki-page-${id}`}>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'classes')}>{t('ui-wiki-section-classes')}</a> › {name}
      </p>
      <h1>{name}</h1>
      <h2>{t('ui-wiki-class-tree')}</h2>
      <p className="wk-muted">
        {t('ui-wiki-class-budget', {
          learnAll: tree.budget.learnAll,
          maxCores: tree.budget.maxCores,
          points: tree.points,
        })}
      </p>
      <TreeDiagram tree={tree} />
      <h2>{t('ui-wiki-class-skills')}</h2>
      {tree.paths.map((path) => (
        <section key={path}>
          <h3>{t(`ui-wiki-path-${path}`)}</h3>
          {tree.skills
            .filter((skill) => skill.path === path)
            .toSorted((a, b) => a.at[1] - b.at[1] || a.at[0] - b.at[0])
            .map((skill) => (
              <SkillEntry key={skill.id} skill={skill} />
            ))}
        </section>
      ))}
    </article>
  )
}

/** One skill: what it is, what it needs, and its five levels. */
function SkillEntry({ skill }: { skill: WikiSkill }) {
  const { t } = useTranslation()
  const first = skill.levels[0]?.[0]?.numbers ?? {}
  return (
    <div className="wk-skill" id={`skill-${skill.id}`}>
      <h4>
        {t(`skill-${skill.id}`)}{' '}
        <small>
          {t(`ui-wiki-skill-kind-${skill.kind}`)}
          {skill.core && ` · ${t('ui-wiki-skill-core')}`}
        </small>
      </h4>
      <p>{t(`skill-${skill.id}.description`, first)}</p>
      {skill.requires.length > 0 && (
        <p className="wk-muted">
          {t('ui-wiki-skill-requires')}:{' '}
          {skill.requires.map((r, index) => (
            <span key={r.skill}>
              {index > 0 && ', '}
              <a href={`#skill-${r.skill}`}>{t(`skill-${r.skill}`)}</a>{' '}
              {t('ui-wiki-skill-level', { level: r.level })}
            </span>
          ))}
        </p>
      )}
      <table className="wk-table">
        <tbody>
          {skill.levels.map((options, index) => (
            <tr key={index}>
              <th>{t('ui-wiki-skill-level', { level: index + 1 })}</th>
              <td className="wk-muted">
                {t('ui-wiki-skill-cost', { points: skill.costs[index] ?? 0 })}
              </td>
              <td>
                {options.map((option) => optionText(t, skill, option)).join(` ${t('ui-wiki-or')} `)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

/** What one choice of a level gives, in words. */
function optionText(
  t: ReturnType<typeof useTranslation>['t'],
  { id: skill, heals }: WikiSkill,
  option: WikiLevelOption,
): string {
  const healing = { damage: 'heal', more_damage: 'more_heal', most_damage: 'most_heal' } as const
  if (heals && option.trait in healing) {
    return t(`ui-wiki-trait-${healing[option.trait as keyof typeof healing]}`, option.numbers)
  }
  if (option.trait === 'effect') return t(`skill-${skill}.effect`, option.numbers)
  if (option.trait === 'more_effect') {
    return t('ui-wiki-trait-more_effect', { text: t(`skill-${skill}.effect`, option.numbers) })
  }
  if (option.trait === 'unlock') return t('ui-wiki-trait-unlock', { power: 0, ...option.numbers })
  return t(`ui-wiki-trait-${option.trait}`, option.numbers)
}
