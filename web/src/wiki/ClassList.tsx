import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { wikiHref } from './wiki-route.ts'

/** Every class with a Mastery Tree, linking to its page. */
export function ClassList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  return (
    <article>
      <h1>{t('ui-wiki-section-classes')}</h1>
      <ul className="wk-list">
        {wiki.classes.map((tree) => (
          <li key={tree.id}>
            <a href={wikiHref(whole, 'classes', tree.id)} data-testid={`wiki-class-${tree.id}`}>
              {t(`class-${tree.id}`)}
            </a>{' '}
            <small className="wk-muted">
              {tree.paths.map((path) => t(`ui-wiki-path-${path}`)).join(' · ')}
            </small>
          </li>
        ))}
      </ul>
    </article>
  )
}
