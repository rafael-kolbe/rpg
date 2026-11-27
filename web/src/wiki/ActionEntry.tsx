import type { WikiAction } from '../protocol/generated/WikiAction.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Window } from '../ui/Window.tsx'
import { rawText } from './raw-text.ts'

/** One action: what the player reads, and what it does in numbers. */
export function ActionEntry({ action }: { action: WikiAction }) {
  const { t } = useTranslation()
  return (
    <Window className="wiki-entry" testId={`wiki-action-${action.id}`}>
      <h3>
        {t(`action-${action.id}`)} <small>{action.id}</small>
        {action.melee && <span className="wiki-entry__tag">{t('ui-wiki-melee')}</span>}
      </h3>
      <p>{t(`action-${action.id}.description`, action.numbers)}</p>
      <p className="wiki-entry__line">
        {t(`ui-wiki-category-${action.category}`)} · {t(`ui-wiki-target-${action.target}`)}
        {action.hits > 1 && ` ×${action.hits}`}
        {action.mpCost > 0 && ` · ${action.mpCost} ${t('ui-stat-mp')}`}
      </p>
      <p className="wiki-entry__line">
        <code>{rawText(action.effect)}</code>
        {action.also !== null && (
          <>
            {' + '}
            <code>{rawText(action.also)}</code>
          </>
        )}
      </p>
      {action.knownBy.length > 0 && (
        <p className="wiki-entry__line">
          {t('ui-wiki-known-by')} {action.knownBy.map((id) => t(`monster-${id}`)).join(', ')}
        </p>
      )}
    </Window>
  )
}
