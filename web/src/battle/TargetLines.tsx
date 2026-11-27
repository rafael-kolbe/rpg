import { useLayoutEffect, useRef } from 'react'

import type { TargetLine } from './intents.ts'

interface Props {
  lines: TargetLine[]
}

const SVG = 'http://www.w3.org/2000/svg'
/** Room left around each avatar before the first and after the last arrow. */
const AVATAR_ROOM = 26
/** Distance between two arrows along a line. */
const ARROW_GAP = 18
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

/** Chevrons along `path`, each pointing the way it runs. */
function placeArrows(path: SVGPathElement, arrows: SVGGElement) {
  arrows.replaceChildren()
  // Layout-free environments (unit tests) cannot measure paths.
  if (typeof path.getTotalLength !== 'function') return
  const length = path.getTotalLength()
  for (let at = AVATAR_ROOM; at <= length - AVATAR_ROOM; at += ARROW_GAP) {
    const here = path.getPointAtLength(at)
    const ahead = path.getPointAtLength(at + 1)
    const angle = (Math.atan2(ahead.y - here.y, ahead.x - here.x) * 180) / Math.PI
    const arrow = document.createElementNS(SVG, 'path')
    arrow.setAttribute('d', 'M -2.5 -3 L 0.5 0 L -2.5 3')
    arrow.setAttribute('transform', `translate(${here.x} ${here.y}) rotate(${angle})`)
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
    path.setAttribute('d', pathBetween(from, to, line.dataset.curved === 'true'))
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
