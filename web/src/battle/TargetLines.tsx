import { useLayoutEffect, useRef } from 'react'

import type { TargetLine } from './intents.ts'

interface Props {
  lines: TargetLine[]
}

const SVG = 'http://www.w3.org/2000/svg'
/** Room left around each avatar before the first and after the last arrow. */
const AVATAR_ROOM = 26
/** About this far apart along a line, evened out to fit it exactly. */
const ARROW_GAP = 72
/** How fast the arrows travel toward the target, in pixels per second. */
const ARROW_SPEED = 20
/** How far a curved line bends away, as a share of its length… */
const BEND = 0.07
/** …but never more than this, so long lines stay close to straight. */
const MAX_BEND = 28

interface Point {
  x: number
  y: number
}

/** Center of the avatar of `id`, relative to `origin`. */
function avatarCenter(field: Element, origin: DOMRect, id: string): Point | null {
  const avatar = field.querySelector(`[data-avatar="${id}"]`)
  if (avatar === null) return null
  const box = avatar.getBoundingClientRect()
  return { x: box.left + box.width / 2 - origin.left, y: box.top + box.height / 2 - origin.top }
}

/**
 * The path from `from` to `to`: straight, or bent to the left of the way it
 * runs, so two lines aiming at each other bend to opposite sides.
 */
function pathBetween(from: Point, to: Point, curved: boolean): string {
  if (!curved) return `M ${from.x} ${from.y} L ${to.x} ${to.y}`
  const dx = to.x - from.x
  const dy = to.y - from.y
  // A quadratic curve peaks halfway to its control point: twice the bend.
  const scale = Math.min(BEND, (2 * MAX_BEND) / Math.max(Math.hypot(dx, dy), 1))
  const control = {
    x: (from.x + to.x) / 2 + dy * scale,
    y: (from.y + to.y) / 2 - dx * scale,
  }
  return `M ${from.x} ${from.y} Q ${control.x} ${control.y} ${to.x} ${to.y}`
}

/** An SVG element with its attributes. */
function svgElement(name: string, attributes: Record<string, string>): SVGElement {
  const element = document.createElementNS(SVG, name)
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value)
  return element
}

/**
 * Chevrons travelling along `path` (its `id` set) toward its end, evenly
 * spaced, fading in by the user's avatar and out by the target's. Each one
 * runs the whole line, started a share of the trip later than the one ahead.
 */
function placeArrows(path: SVGPathElement, arrows: SVGGElement) {
  arrows.replaceChildren()
  // Layout-free environments (unit tests) cannot measure paths.
  if (typeof path.getTotalLength !== 'function') return
  const length = path.getTotalLength()
  const span = length - 2 * AVATAR_ROOM
  if (span <= 0) return
  const count = Math.max(1, Math.round(span / ARROW_GAP))
  const seconds = span / ARROW_SPEED
  const timing = { dur: `${seconds}s`, repeatCount: 'indefinite' }
  for (let index = 0; index < count; index++) {
    const begin = `${(-index * seconds) / count}s`
    const arrow = svgElement('path', { d: 'M -2.5 -3 L 0.5 0 L -2.5 3', opacity: '0' })
    const motion = svgElement('animateMotion', {
      ...timing,
      begin,
      rotate: 'auto',
      calcMode: 'linear',
      keyPoints: `${AVATAR_ROOM / length};${1 - AVATAR_ROOM / length}`,
      keyTimes: '0;1',
    })
    motion.append(svgElement('mpath', { href: `#${path.id}` }))
    const fade = svgElement('animate', {
      ...timing,
      begin,
      attributeName: 'opacity',
      values: '0;0.85;0.85;0',
      keyTimes: '0;0.15;0.85;1',
    })
    arrow.append(motion, fade)
    arrows.append(arrow)
  }
}

/** Moves every line of `svg` onto the avatars it joins, hiding the broken ones. */
function placeLines(svg: SVGSVGElement) {
  const field = svg.parentElement
  if (field === null) return
  const origin = svg.getBoundingClientRect()
  for (const line of svg.querySelectorAll<SVGGElement>('.target-line')) {
    const from = avatarCenter(field, origin, line.dataset.from ?? '')
    const to = avatarCenter(field, origin, line.dataset.to ?? '')
    const path = line.querySelector<SVGPathElement>('.target-line__path')
    const arrows = line.querySelector<SVGGElement>('.target-line__arrows')
    line.style.visibility = from && to ? 'visible' : 'hidden'
    if (!from || !to || !path || !arrows) continue
    const d = pathBetween(from, to, line.dataset.curved === 'true')
    // The battle renders every tick: rebuilding unmoved arrows would restart
    // their trip each time.
    if (path.getAttribute('d') === d) continue
    path.setAttribute('d', d)
    path.id = `target-line-${line.dataset.from}-${line.dataset.to}`
    placeArrows(path, arrows)
  }
}

/**
 * Lines from each combatant about to act to its targets, arrows showing the
 * way: red for enemies, blue for the party. Drawn behind the combatants;
 * must be a child of the element holding the avatars. Positions come from
 * the layout, so they are written straight to the SVG after every render and
 * on resize instead of going through state.
 */
export function TargetLines({ lines }: Props) {
  const svg = useRef<SVGSVGElement>(null)

  useLayoutEffect(() => {
    if (svg.current) placeLines(svg.current)
  })

  useLayoutEffect(() => {
    const node = svg.current
    if (!node?.parentElement) return
    const observer = new ResizeObserver(() => placeLines(node))
    observer.observe(node.parentElement)
    return () => observer.disconnect()
  }, [])

  return (
    <svg ref={svg} className="target-lines" aria-hidden="true" data-testid="target-lines">
      {lines.map(({ from, to, side, curved }) => (
        <g
          key={`${from}-${to}`}
          className={`target-line target-line--${side}`}
          data-from={from}
          data-to={to}
          data-curved={curved}
        >
          <path className="target-line__path" />
          <g className="target-line__arrows" />
        </g>
      ))}
    </svg>
  )
}
