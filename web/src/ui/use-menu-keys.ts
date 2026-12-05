import { useEffect } from 'react'

/**
 * What a key means to a menu, whatever key sent it. `confirm-held` is a
 * confirm key still down after the first press (keyboard auto-repeat);
 * `memory` switches the action memory; `withdraw` takes back a battle command;
 * `ambush` ambushes from the map; `hero-prev`/`hero-next` turn a menu
 * screen's hero carousel.
 */
export type MenuKey =
  | 'up'
  | 'down'
  | 'left'
  | 'right'
  | 'confirm'
  | 'confirm-held'
  | 'cancel'
  | 'next'
  | 'memory'
  | 'withdraw'
  | 'ambush'
  | 'look'
  | 'time'
  | 'board'
  | 'escape'
  | 'hero-prev'
  | 'hero-next'

// Z/X beside Enter/Escape: the classic console layout, reachable with one hand.
const KEYS: Record<string, MenuKey> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  Enter: 'confirm',
  z: 'confirm',
  Z: 'confirm',
  Escape: 'cancel',
  Backspace: 'cancel',
  x: 'cancel',
  X: 'cancel',
  Tab: 'next',
  m: 'memory',
  M: 'memory',
  c: 'withdraw',
  C: 'withdraw',
  a: 'ambush',
  A: 'ambush',
  l: 'look',
  L: 'look',
  t: 'time',
  T: 'time',
  b: 'board',
  B: 'board',
  f: 'escape',
  F: 'escape',
  // A menu screen's hero carousel.
  q: 'hero-prev',
  Q: 'hero-prev',
  e: 'hero-next',
  E: 'hero-next',
  PageUp: 'hero-prev',
  PageDown: 'hero-next',
}

const MOVES = new Set<MenuKey>(['up', 'down', 'left', 'right'])

/**
 * What a key press means to a menu: its key; `confirm-held` for a confirm
 * key still down; `held` for any other non-movement key still down (it is
 * swallowed: those fire once per press); `null` for a key menus ignore.
 *
 * @example menuKeyOf('ArrowUp', true) // 'up' (movement repeats)
 */
export function menuKeyOf(key: string, repeat: boolean): MenuKey | 'held' | null {
  const menuKey = KEYS[key]
  if (menuKey === undefined) return null
  if (!repeat || MOVES.has(menuKey)) return menuKey
  return menuKey === 'confirm' ? 'confirm-held' : 'held'
}

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLSelectElement ||
    target instanceof HTMLTextAreaElement
  )
}

/**
 * Calls `onKey` for menu keys pressed anywhere on the page while `enabled`,
 * except while typing in a form field or holding a modifier. When `onKey`
 * returns `true` the key is consumed: no scrolling, no focus move and no
 * click on a focused button (which would run the command twice). Movement
 * keys auto-repeat; a held confirm key repeats as `confirm-held`; other keys
 * fire once per press.
 */
export function useMenuKeys(onKey: (key: MenuKey) => boolean, enabled = true): void {
  useEffect(() => {
    if (!enabled) return
    const listener = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.altKey || event.metaKey || isTyping(event.target)) return
      const key = menuKeyOf(event.key, event.repeat)
      if (key === null) return
      if (key === 'held') {
        event.preventDefault()
        return
      }
      if (key === 'confirm-held') {
        onKey(key)
        event.preventDefault()
        return
      }
      if (onKey(key)) event.preventDefault()
    }
    window.addEventListener('keydown', listener)
    return () => window.removeEventListener('keydown', listener)
  }, [onKey, enabled])
}
