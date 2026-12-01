import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react'

import { classNames } from '../utils/class-names.ts'
import { useMenuKeys, type MenuKey } from './use-menu-keys.ts'
import { moveCursor } from './menu-cursor.ts'

export interface MenuEntry {
  key: string
  label: ReactNode
  /** Right-aligned extra (MP cost, item count). */
  detail?: ReactNode
  disabled?: boolean
  onSelect: () => void
}

interface Props {
  /** Entries in reading order; `null` leaves an empty cell (a grid gap). */
  entries: (MenuEntry | null)[]
  /** Cells per row: 1 is a plain list, more makes a grid. */
  columns?: number
  /** Whether the keyboard drives this list (only one list at a time). */
  keyboard?: boolean
  /** Escape/X: leave the list. */
  onCancel?: () => void
  /** Entry the cursor starts on, when it exists and is enabled. */
  initialKey?: string
  /** Told the entry under the cursor whenever it changes. */
  onCursor?: (key: string) => void
  /** The list's test id; each entry gets `<testId>-<key>`. */
  testId?: string
}

/**
 * Selectable menu entries with a cursor, as a list or a grid. Arrows move the
 * cursor (left and right change column, up and down change row), skipping
 * gaps; a disabled entry can be pointed at, not chosen. The cursor starts on
 * `initialKey` or the first enabled entry; remount the list (`key`) to reset
 * it.
 */
export function MenuList({
  entries,
  columns = 1,
  keyboard = false,
  onCancel,
  initialKey,
  onCursor,
  testId,
}: Props) {
  const [cursor, setCursor] = useState(() => {
    const initial = entries.findIndex((e) => e !== null && e.key === initialKey && !e.disabled)
    if (initial >= 0) return initial
    const enabled = entries.findIndex((e) => e !== null && !e.disabled)
    return enabled >= 0
      ? enabled
      : Math.max(
          0,
          entries.findIndex((e) => e !== null),
        )
  })
  const current = Math.min(cursor, entries.length - 1)
  const cursorEntry = useRef<HTMLButtonElement>(null)

  const cursorKey = entries[current]?.key

  // Keeps the keyboard cursor visible when the list scrolls inside its
  // window; only when the cursor moves, so the mouse wheel stays free.
  // At the first or last entry the window scrolls all the way, so its
  // margin shows too.
  const atEdge = current === 0 ? 'top' : current === entries.length - 1 ? 'bottom' : null
  useEffect(() => {
    if (!keyboard || cursorKey === undefined) return
    const entry = cursorEntry.current
    const box = atEdge === null ? null : scrollingParent(entry)
    if (box) box.scrollTop = atEdge === 'top' ? 0 : box.scrollHeight
    else entry?.scrollIntoView({ block: 'nearest' })
  }, [keyboard, cursorKey, atEdge])

  useEffect(() => {
    if (cursorKey !== undefined) onCursor?.(cursorKey)
  }, [cursorKey, onCursor])

  const present = entries.map((entry) => entry !== null)
  useMenuKeys((key: MenuKey) => {
    switch (key) {
      case 'up':
      case 'down':
      case 'left':
      case 'right':
        // A plain list has no columns: left and right stay free for the screen.
        if (columns === 1 && (key === 'left' || key === 'right')) return false
        setCursor(moveCursor(present, columns, current, key))
        return true
      case 'confirm': {
        const entry = entries[current]
        if (entry && !entry.disabled) entry.onSelect()
        return true
      }
      case 'cancel':
        if (!onCancel) return false
        onCancel()
        return true
      default:
        return false
    }
  }, keyboard)

  const style = { '--columns': columns } as CSSProperties
  return (
    <ul
      className={classNames('menu-list', columns > 1 && 'menu-list--grid')}
      style={style}
      data-testid={testId}
    >
      {entries.map((entry, index) =>
        entry === null ? (
          // A gap holds its cell; only its position tells it apart.
          <li key={`gap-${index}`} className="menu-list__gap" aria-hidden="true" />
        ) : (
          // On the item, not the button: a disabled button gets no mouse events,
          // and a disabled entry is still pointed at.
          <li key={entry.key} onMouseEnter={() => setCursor(index)}>
            <button
              type="button"
              className={classNames(
                'menu-list__entry',
                keyboard && index === current && 'menu-list__entry--cursor',
              )}
              ref={index === current ? cursorEntry : undefined}
              disabled={entry.disabled}
              onClick={entry.onSelect}
              data-testid={testId === undefined ? undefined : `${testId}-${entry.key}`}
            >
              <span>{entry.label}</span>
              {entry.detail !== undefined && <span>{entry.detail}</span>}
            </button>
          </li>
        ),
      )}
    </ul>
  )
}

/** The nearest ancestor of `element` that scrolls, if any. */
function scrollingParent(element: HTMLElement | null): HTMLElement | null {
  for (let at = element?.parentElement ?? null; at !== null; at = at.parentElement) {
    const { overflowY } = getComputedStyle(at)
    if ((overflowY === 'auto' || overflowY === 'scroll') && at.scrollHeight > at.clientHeight) {
      return at
    }
  }
  return null
}
