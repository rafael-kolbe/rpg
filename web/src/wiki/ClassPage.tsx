import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { SkillEntry } from './SkillEntry.tsx'
import { SkillGrid } from './SkillGrid.tsx'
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
      <SkillGrid tree={tree} />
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
