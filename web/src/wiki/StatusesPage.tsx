import type { Wiki } from '../protocol/generated/Wiki.ts'
import { useTranslation } from '../i18n/use-translation.ts'

/** Every status and what it does. */
export function StatusesPage({ wiki }: { wiki: Wiki }) {
  const { t } = useTranslation()
  return (
    <article>
      <h1>{t('ui-wiki-section-statuses')}</h1>
      <table className="wk-table">
        <thead>
          <tr>
            <th>{t('ui-wiki-col-status')}</th>
            <th>{t('ui-wiki-col-effect')}</th>
          </tr>
        </thead>
        <tbody>
          {wiki.statuses.map((status) => (
            <tr key={status} data-testid={`wiki-status-${status}`}>
              <th>{t(`ui-status-${status}`)}</th>
              <td>{t(`ui-wiki-status-about-${status}`)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </article>
  )
}
