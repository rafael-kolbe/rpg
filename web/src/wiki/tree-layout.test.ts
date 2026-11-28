import { describe, expect, test } from 'vitest'

import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { arrowsOf, BOX, boxAt, diagramSize, GAP, LEFT, otherPathNeeds } from './tree-layout.ts'

const skill = (id: string, at: [number, number], requires: [string, number][] = []): WikiSkill => ({
  id,
  kind: 'technic',
  path: 'combat',
  core: false,
  heals: false,
  at,
  requires: requires.map(([s, level]) => ({ skill: s, level })),
  levels: [],
  costs: [],
})

describe('tree layout', () => {
  test('boxes sit on a grid after the path names', () => {
    expect(boxAt([0, 0])).toEqual({ x: LEFT, y: 0 })
    expect(boxAt([2, 1])).toEqual({
      x: LEFT + 2 * (BOX.width + GAP.x),
      y: BOX.height + GAP.y,
    })
  })

  test('an arrow to a later column turns in the gap before it', () => {
    const [arrow] = arrowsOf([skill('a', [0, 0]), skill('b', [1, 0], [['a', 3]])])
    const end = boxAt([1, 0])
    expect(arrow?.level).toBe(3)
    expect(arrow?.path).toBe(
      `M${LEFT + BOX.width} ${BOX.height / 2} H${end.x - GAP.x / 2} V${BOX.height / 2} H${end.x}`,
    )
  })

  test('an arrow across columns runs along the gap above the target', () => {
    const [arrow] = arrowsOf([skill('a', [0, 1]), skill('b', [2, 1], [['a', 1]])])
    const end = boxAt([2, 1])
    const start = LEFT + BOX.width
    const mid = end.y + BOX.height / 2
    expect(arrow?.path).toBe(
      `M${start} ${mid} H${start + GAP.x / 2} V${end.y - GAP.y / 2} H${end.x - GAP.x / 2} V${mid} H${end.x}`,
    )
  })

  test('arrows into one skill end at different heights', () => {
    const arrows = arrowsOf([
      skill('a', [0, 0]),
      skill('b', [0, 1]),
      skill(
        'c',
        [1, 0],
        [
          ['a', 1],
          ['b', 2],
        ],
      ),
    ])
    expect(arrows.map((a) => a.label.y)).toEqual([BOX.height / 3 - 2, (2 * BOX.height) / 3 - 2])
  })

  test('a skill of another path is written in the box, not drawn', () => {
    const elemental = { ...skill('cut', [0, 1]), path: 'elemental' }
    const charge = {
      ...skill(
        'charge',
        [1, 1],
        [
          ['strike', 2],
          ['cut', 3],
        ],
      ),
      path: 'elemental',
    }
    const skills = [skill('strike', [0, 0]), elemental, charge]
    expect(arrowsOf(skills).map((a) => a.key)).toEqual(['cut->charge'])
    expect(otherPathNeeds(charge, skills)).toEqual([{ skill: 'strike', level: 2 }])
  })

  test('the diagram holds every column and row', () => {
    expect(diagramSize([skill('a', [0, 0]), skill('b', [2, 3])])).toEqual({
      width: LEFT + 3 * (BOX.width + GAP.x),
      height: 4 * (BOX.height + GAP.y),
    })
  })
})
