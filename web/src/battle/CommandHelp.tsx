import { useTranslation } from '../i18n/use-translation.ts'
import { Window } from '../ui/Window.tsx'

/** What the Description window shows. */
export interface Help {
  /** What it does. */
  text?: string
  /** MP cost, or how many are left of an item. */
  cost?: string
}

/** The Description window beside the commands. */
export function CommandHelp({ help }: { help: Help }) {
  const { t } = useTranslation()
  return (
    <Window className="command-help" testId="command-help">
      <p className="command-help__title">{t('ui-command-description')}</p>
      {help.text !== undefined && <p className="command-help__text">{help.text}</p>}
      {help.cost !== undefined && <p className="command-help__cost">{help.cost}</p>}
    </Window>
  )
}
