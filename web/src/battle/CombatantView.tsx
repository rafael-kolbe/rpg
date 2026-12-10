import type { CombatantState } from '../protocol/generated/CombatantState.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Gauge } from '../ui/Gauge.tsx'
import { Portrait } from '../avatars/Portrait.tsx'
import { AnalysisIcons } from './AnalysisIcons.tsx'
import { classNames } from '../utils/class-names.ts'
import { isText, wordOf, type Popup, type Strike } from './popups.ts'
import { StatusIcon } from './StatusIcon.tsx'
import { Vitals } from './Vitals.tsx'

interface Props {
  combatant: CombatantState
  popups: Popup[]
  strikes: Strike[]
  targetable: boolean
  /** The keyboard cursor is on it (a target, or a command to take back). */
  cursor: boolean
  /** The hero the command menu serves. */
  choosing: boolean
  /** The name of its coming action (an enemy's intent, a hero's command). */
  intent: string | null
  /** What the command being aimed would do to it. */
  preview: string | null
  onTarget: () => void
}

/** The kind of foe to mark over its level: a summon, or a rank above common. */
function foeKind(combatant: CombatantState): string | null {
  if (combatant.summoned) return 'summon'
  return combatant.rank === 'common' ? null : combatant.rank
}

/**
 * One combatant: portrait, its level over it, name, HP, MP and ATB under it, its
 * coming action, statuses and floating numbers.
 */
export function CombatantView({
  combatant,
  popups,
  strikes,
  targetable,
  cursor,
  choosing,
  intent,
  preview,
  onTarget,
}: Props) {
  const { t } = useTranslation()
  const word = (popup: Parameters<typeof wordOf>[0]) => {
    const { id, item, status } = wordOf(popup)
    return t(id, {
      ...(item !== undefined && { item: t(item) }),
      ...(status !== undefined && { status: t(status) }),
    })
  }
  const name = t(combatant.name)
  const className = classNames(
    'combatant',
    `combatant--${combatant.side}`,
    combatant.hp === 0 && 'combatant--knocked-out',
    combatant.fled && 'combatant--fled',
    targetable && 'combatant--targetable',
    cursor && 'combatant--cursor',
    choosing && 'combatant--choosing',
  )

  return (
    <button
      type="button"
      className={className}
      disabled={!targetable}
      onClick={onTarget}
      data-testid={`combatant-${combatant.id}`}
      aria-label={name}
      title={name}
    >
      <span className="combatant__avatar" aria-hidden="true" data-avatar={combatant.id}>
        <Portrait nameId={combatant.name} />
        {combatant.analysis !== null && <AnalysisIcons analysis={combatant.analysis} />}
        {strikes.map((strike) => (
          <span key={strike.key} className={`strike strike--${strike.kind}`} />
        ))}
      </span>
      <span className="combatant__level" data-testid="combatant-level">
        {t('ui-menu-level', { level: combatant.level })}
        {foeKind(combatant) !== null && (
          <span className={`combatant__rank combatant__rank--${foeKind(combatant)}`}>
            {t(`ui-foe-${foeKind(combatant)}`)}
          </span>
        )}
      </span>
      <span className="combatant__name">{name}</span>
      <span className="combatant__vitals">
        <Vitals combatant={combatant} />
      </span>
      <span className="combatant__atb">
        <Gauge value={combatant.atb} max={combatant.atbFull} variant="atb" />
        {intent !== null && (
          <span className="combatant__intent" data-testid="intent">
            {intent}
          </span>
        )}
      </span>
      {preview !== null && (
        <span className="combatant__preview" data-testid="preview">
          {preview}
        </span>
      )}
      <span className="combatant__statuses">
        {combatant.statuses.map((status) => (
          <StatusIcon key={status.kind} status={status} />
        ))}
      </span>
      {/* Over the avatar's place, so popups line up with it on both sides. */}
      <span className="combatant__popups">
        {popups.map((popup) => (
          <span
            key={popup.key}
            className={
              isText(popup)
                ? classNames('popup popup--text', popup.element && `popup--${popup.element}`)
                : classNames(
                    'popup',
                    `popup--${popup.kind}`,
                    popup.element && `popup--${popup.element}`,
                  )
            }
            data-testid="popup"
          >
            {isText(popup)
              ? word(popup)
              : popup.sums
                ? t('ui-popup-combo', { hits: popup.sums.hits, amount: popup.amount })
                : amountOf(popup)}
          </span>
        ))}
      </span>
    </button>
  )
}

/**
 * A number popup's text: restored HP and MP say so, a critical shouts,
 * damage is the number.
 */
function amountOf(popup: { kind: string; amount: number }): string {
  if (popup.kind === 'heal') return `+${popup.amount} HP`
  if (popup.kind === 'mp') return `+${popup.amount} MP`
  if (popup.kind === 'critical') return `${popup.amount}!!!`
  return String(popup.amount)
}
