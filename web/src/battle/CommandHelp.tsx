import { useTranslation } from '../i18n/use-translation.ts'
import { Window } from '../ui/Window.tsx'
import { StatLines } from '../ui/StatLines.tsx'

/** What the Description window shows. */
export interface Help {
  /** What it does. */
  text?: string
  /** MP cost, or how many are left of an item. */
  cost?: string
  /** A skill's power (of each blow), beside the cost. */
  power?: string
  /** Its numbers and rules, and what the hero's traits add that they do
   * not show (targets, a critical or an echo), one line each. */
  stats?: string[]
}

/** The Description window beside the commands. */
export function CommandHelp({ help }: { help: Help }) {
  const { t } = useTranslation()
  return (
    <Window className="command-help" testId="command-help">
      <p className="command-help__title">{t('ui-command-description')}</p>
      {help.text !== undefined && <p className="command-help__text">{help.text}</p>}
      {(help.cost !== undefined || help.power !== undefined) && (
        <p className="command-help__cost">
          {[help.cost, help.power].filter((part) => part !== undefined).join(' · ')}
        </p>
      )}
      <StatLines lines={help.stats ?? []} testId="command-stats" />
    </Window>
  )
}
