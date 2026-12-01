import type { TraitFamily } from './skill-text.ts'

/** One drawing per family, on a 16×16 grid, stroked in the text color. */
const DRAWINGS: Record<TraitFamily, string> = {
  // A key: level 1 opens the skill.
  unlock: 'M2.5 8a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0M7.5 8H14M12 8v2.5M14 8v2',
  // A sword.
  damage: 'M3 13L11.5 4.5M9.5 2.5H13.5V6.5M2 11l3 3M4 10l2 2',
  // A cross.
  heal: 'M8 2.5v11M2.5 8h11',
  // A four-pointed sparkle.
  effect: 'M8 1.5L9.5 6.5L14.5 8L9.5 9.5L8 14.5L6.5 9.5L1.5 8L6.5 6.5Z',
  // A drop of venom.
  status: 'M8 2C8 2 3.5 7.5 3.5 10.5a4.5 4.5 0 0 0 9 0C12.5 7.5 8 2 8 2Z',
  // An hourglass.
  duration: 'M4 2h8M4 14h8M5 2c0 3.5 6 3.5 6 6s-6 2.5-6 6M11 2c0 3.5-6 3.5-6 6s6 2.5 6 6',
  // A crosshair.
  target: 'M3 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0M8 1v4M8 11v4M1 8h4M11 8h4',
  // Two slashes.
  hit: 'M2.5 12.5L8.5 3.5M7.5 12.5L13.5 3.5',
  // A star.
  critical: 'M8 1.5l1.9 4.1 4.4.5-3.3 3 .9 4.4L8 11.3l-3.9 2.2.9-4.4-3.3-3 4.4-.5Z',
  // Rings spreading out.
  echo: 'M6.5 8a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0M4 4.5a5 5 0 0 0 0 7M12 4.5a5 5 0 0 1 0 7M2 2.5a8 8 0 0 0 0 11M14 2.5a8 8 0 0 1 0 11',
  // A drop of mana, less of it.
  mp: 'M7 2C7 2 2.5 7.5 2.5 10.5a4.5 4.5 0 0 0 9 0C11.5 7.5 7 2 7 2ZM10.5 13.5H15',
}

/**
 * The icon of a Mastery Tree choice. Decorative: the tag next to it says
 * the same.
 */
export function TraitIcon({ family }: { family: TraitFamily }) {
  return (
    <span className={`trait-icon trait-icon--${family}`} aria-hidden="true">
      <svg viewBox="0 0 16 16" width="16" height="16">
        <path d={DRAWINGS[family]} />
      </svg>
    </span>
  )
}
