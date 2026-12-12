import type { ReactNode } from 'react'

import type { StatusKind } from '../protocol/generated/StatusKind.ts'
import type { StatusState } from '../protocol/generated/StatusState.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { classNames } from '../utils/class-names.ts'
import { percentOf } from '../utils/percent.ts'

/** Glyphs drawn inside the 24×24 badge, within 6..18 to clear the border. */
const GLYPHS: Record<StatusKind, ReactNode> = {
  poison: (
    <>
      <path d="M12 5c-3 4-4.5 6.5-4.5 8.5a4.5 4.5 0 0 0 9 0C16.5 11.5 15 9 12 5z" />
      <circle className="status-icon__cut" cx="10.5" cy="13.5" r="1.2" />
    </>
  ),
  regen: <path d="M10.5 6h3v4.5H18v3h-4.5V18h-3v-4.5H6v-3h4.5z" />,
  sleep: <path className="status-icon__line" d="M7 7h5l-5 5h5M13 12h4l-4 5h4" />,
  silence: (
    <>
      <path d="M6 7h12v7h-6l-3.5 3v-3H6z" />
      <path className="status-icon__line status-icon__cross" d="M5 18L19 5" />
    </>
  ),
  exhaust: (
    <>
      <path className="status-icon__line" d="M7 17c3-1 4-4 5-10M12 7c1 4 3 8 5 10" />
      <path className="status-icon__line status-icon__cross" d="M5 18L19 5" />
    </>
  ),
  haste: <path className="status-icon__line" d="M6.5 7l5 5-5 5M12.5 7l5 5-5 5" />,
  slow: <path className="status-icon__line" d="M7 6h10M7 18h10M8 6l8 12M16 6l-8 12" />,
  barrier: <path d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z" />,
  well_rested: <path d="M14.5 6a6 6 0 1 0 3.5 9.5A6.5 6.5 0 0 1 14.5 6z" />,
  magic_barrier: (
    <>
      <path d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z" />
      <path
        className="status-icon__cut"
        d="M12 8.5l1 2.3 2.4.2-1.8 1.6.6 2.4-2.2-1.3-2.2 1.3.6-2.4-1.8-1.6 2.4-.2z"
      />
    </>
  ),
  guard: (
    <>
      <path className="status-icon__line" d="M6 18L17 7M8.5 7.5l8 8" />
      <path d="M15.5 5.5l3 3-2 2-3-3z" />
    </>
  ),
  cover: (
    <>
      <path d="M14 5.5l4.5 1.5v3.5c0 2.8-1.8 4.5-4.5 5.3-2.7-.8-4.5-2.5-4.5-5.3V7z" />
      <path className="status-icon__line" d="M6 9v4.5c0 2.2 1.4 3.6 3.5 4.3" />
    </>
  ),
  analyzed: (
    <>
      <circle className="status-icon__line" cx="10.5" cy="10.5" r="4" />
      <path className="status-icon__line" d="M13.5 13.5L18 18" />
    </>
  ),
  focus: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="5.5" />
      <circle cx="12" cy="12" r="2" />
    </>
  ),
  paralyze: <path className="status-icon__line" d="M13 5l-5 7.5h4l-1 6.5 5-8h-4z" />,
  flight: (
    <path
      className="status-icon__line"
      d="M12 15c-1.5-3-4-4.5-6.5-4.5 1.5 2.5 3.5 4 6.5 4.5zm0 0c1.5-3 4-4.5 6.5-4.5-1.5 2.5-3.5 4-6.5 4.5zM12 15v3"
    />
  ),
  timeless: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="5.5" />
      <path className="status-icon__line" d="M12 8.5V12h3M6 18L18 6" />
    </>
  ),
  death: (
    <>
      <path d="M12 5.5a5 5 0 0 0-5 5v3l1.5 1.5V18h7v-3l1.5-1.5v-3a5 5 0 0 0-5-5z" />
      <circle className="status-icon__cut" cx="10" cy="11" r="1.2" />
      <circle className="status-icon__cut" cx="14" cy="11" r="1.2" />
    </>
  ),
  distracted: (
    <path
      className="status-icon__line"
      d="M12 11a1 1 0 1 1-1 1a2.5 2.5 0 1 1 2.5 2.5a4.5 4.5 0 1 1 4.5-4.5"
    />
  ),
  stun: (
    <path
      className="status-icon__line"
      d="M12 6l1.5 4h4l-3.3 2.4 1.3 4-3.5-2.5-3.5 2.5 1.3-4L6.5 10h4z"
    />
  ),
  provoked: (
    <>
      <path className="status-icon__line" d="M12 6v8" />
      <circle cx="12" cy="17.5" r="1.3" />
    </>
  ),
  break: (
    <>
      <path d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z" />
      <path className="status-icon__cut" d="M12 6l-1.5 4 2 2-1.5 6" />
    </>
  ),
  bleeding: <path d="M12 5c-2.5 4-4 6-4 8.5a4 4 0 0 0 8 0C16 11 14.5 9 12 5z" />,
  disease: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="3" />
      <circle cx="12" cy="7" r="1.6" />
      <circle cx="7.5" cy="15" r="1.6" />
      <circle cx="16.5" cy="15" r="1.6" />
    </>
  ),
  blind: (
    <>
      <path className="status-icon__line" d="M5.5 12c2-3.5 11-3.5 13 0-2 3.5-11 3.5-13 0z" />
      <path className="status-icon__line status-icon__cross" d="M6 18L18 6" />
    </>
  ),
  burn: (
    <path d="M12 5c1 3 4 4.5 4 8a4 4 0 0 1-8 0c0-2 1-3 2-4 0 1.5 1 2.5 2 2.5-1-2.5 0-4.5 0-6.5z" />
  ),
  freeze: <path className="status-icon__line" d="M12 5.5v13M6.4 8.8l11.2 6.4M6.4 15.2l11.2-6.4" />,
  electrified: <path d="M13.5 5L8 13h3.5L10 19l6-8.5h-3.5z" />,
  shadow_bind: (
    <>
      <circle className="status-icon__line" cx="9" cy="12" r="3" />
      <circle className="status-icon__line" cx="15" cy="12" r="3" />
    </>
  ),
  weakened: <path className="status-icon__line" d="M12 6v11M7.5 12.5L12 17l4.5-4.5" />,
  redemption: (
    <>
      <path d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z" />
      <path className="status-icon__cut" d="M12 8.5v7M9.5 11h5" />
    </>
  ),
  reflect_shield: (
    <>
      <path d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z" />
      <path className="status-icon__cut" d="M9 13l3-3 3 3" />
    </>
  ),
  aegis: (
    <>
      <ellipse className="status-icon__line" cx="12" cy="7" rx="4.5" ry="1.5" />
      <path d="M12 10l4.5 1.5v2.5c0 2.5-2 3.8-4.5 4.5-2.5-.7-4.5-2-4.5-4.5v-2.5z" />
    </>
  ),
  blessing: <path d="M10.5 6h3v4.5H18v3h-4.5V18h-3v-4.5H6v-3h4.5z" />,
  mind_elevation: <path className="status-icon__line" d="M12 18V7M7.5 11.5L12 7l4.5 4.5M8 6h8" />,
  fortress: <path d="M7 18V9h2V7h2v2h2V7h2v2h2v9z" />,
  eagle_eye: (
    <>
      <path className="status-icon__line" d="M5.5 12c2-3.5 11-3.5 13 0-2 3.5-11 3.5-13 0z" />
      <circle cx="12" cy="12" r="2" />
    </>
  ),
  quick_reload: <path className="status-icon__line" d="M7 7l4 5-4 5M13 7l4 5-4 5" />,
  steady_aim: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="5" />
      <path className="status-icon__line" d="M12 5v4M12 15v4M5 12h4M15 12h4" />
    </>
  ),
  light_step: (
    <path className="status-icon__line" d="M7 17c3-1 6-5 10-10-1 5-5 9-10 10zM9 15l3-3" />
  ),
  camouflage: <path d="M12 5c4 2 6 5 6 8a6 6 0 0 1-12 0c0-3 2-6 6-8z" />,
  battle_cry: <path d="M6 10h3l6-4v12l-6-4H6z" />,
  sacred_weapon: (
    <path className="status-icon__line" d="M15.5 5.5l3 3-8 8-3-3zM8 15l-2.5 2.5M10 10.5L13.5 14" />
  ),
  arcane_barrier: (
    <path className="status-icon__line" d="M12 5.5l5.5 3.2v6.6L12 18.5l-5.5-3.2V8.7z" />
  ),
  unbreakable_oath: (
    <>
      <rect x="7.5" y="11" width="9" height="7" rx="1" />
      <path className="status-icon__line" d="M9.5 11V9a2.5 2.5 0 0 1 5 0v2" />
    </>
  ),
  elemental_seal: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="5.5" />
      <path className="status-icon__line" d="M12 8l3 6H9z" />
    </>
  ),
  sacred_veil: (
    <>
      <path className="status-icon__line" d="M7 17V11a5 5 0 0 1 10 0v6" />
      <path d="M10.5 9.5h3v1.5H15v2h-1.5v3h-3v-3H9v-2h1.5z" />
    </>
  ),
  element_aura: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="6" />
      <circle cx="12" cy="12" r="2.5" />
    </>
  ),
  serenity: <path d="M12 6c2.5 3 4 5 4 7a4 4 0 0 1-8 0c0-2 1.5-4 4-7zM6 18h12v1H6z" />,
  studied: (
    <>
      <circle className="status-icon__line" cx="11" cy="11" r="4" />
      <path className="status-icon__line" d="M14 14l4 4" />
    </>
  ),
  marked: (
    <>
      <circle className="status-icon__line" cx="12" cy="12" r="5.5" />
      <path className="status-icon__line" d="M12 6v12M6 12h12" />
    </>
  ),
  impetus: <path className="status-icon__line" d="M7 12.5l5-5 5 5M7 17.5l5-5 5 5" />,
  frenzy: (
    <>
      <path d="M12 5l2 4.5 4-1.5-2 4 3 2.5-4.5.5-.5 4.5-2-3.5-2 3.5-.5-4.5L5 14.5l3-2.5-2-4 4 1.5z" />
    </>
  ),
  elemental_barrier: (
    <>
      <path
        className="status-icon__line"
        d="M12 5.5l6 2v4.5c0 3.5-2.5 5.5-6 6.5-3.5-1-6-3-6-6.5V7.5z"
      />
      <circle cx="12" cy="11.5" r="2.2" />
    </>
  ),
  steadfast: (
    <>
      <path d="M12 5.5l5.5 2v4.5c0 3-2.5 5.5-5.5 6.5-3-1-5.5-3.5-5.5-6.5V7.5z" />
      <path className="status-icon__cut" d="M9.5 12h5" />
    </>
  ),
}

/** The badge border, starting at 12 o'clock and going clockwise. */
const BORDER = 'M12 1.5H22.5V22.5H1.5V1.5Z'

/**
 * A square status badge with its own icon; the name is the tooltip. On a
 * timed status the border is a clock: it empties clockwise from the top as
 * the time runs out. Red border for harmful statuses, blue for the rest;
 * the charges left, on a status that counts them, in the corner.
 */
export function StatusIcon({ status }: { status: StatusState }) {
  const { t } = useTranslation()
  const name = t(`ui-status-${status.kind}`)
  const { timer } = status
  const left = timer === null ? 100 : percentOf(timer.remainingTicks, timer.durationTicks)

  return (
    <span
      className={classNames(
        'status-icon',
        `status-icon--${status.kind}`,
        status.harmful && 'status-icon--harmful',
      )}
      title={name}
      role="img"
      aria-label={name}
      data-testid={`status-${status.kind}`}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path className="status-icon__track" d={BORDER} />
        <path
          className="status-icon__border"
          d={BORDER}
          pathLength={100}
          strokeDasharray="100 100"
          strokeDashoffset={left - 100}
        />
        <g className="status-icon__glyph">{GLYPHS[status.kind]}</g>
      </svg>
      {status.charges !== undefined && (
        <span className="status-icon__corner" data-testid={`status-charges-${status.kind}`}>
          {status.charges}
        </span>
      )}
    </span>
  )
}
