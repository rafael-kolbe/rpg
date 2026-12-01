import { useTranslation } from '../i18n/use-translation.ts'
import { Window } from '../ui/Window.tsx'
import { classNames } from '../utils/class-names.ts'

/** Modifiers listed in one column; more take two. */
const SHORT_LIST = 3

/** What the Description window shows. */
export interface Help {
  /** What it does. */
  text?: string
  /** MP cost, or how many are left of an item. */
  cost?: string
  /** A skill's power (of each blow), beside the cost. */
  power?: string
  /** What the hero's chosen traits added to the skill, one line each. */
  modifiers?: string[]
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
      {help.modifiers !== undefined && help.modifiers.length > 0 && (
        <ul
          className={classNames(
            'command-help__modifiers',
            help.modifiers.length > SHORT_LIST && 'command-help__modifiers--wide',
          )}
          data-testid="command-modifiers"
        >
          {help.modifiers.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      )}
    </Window>
  )
}
