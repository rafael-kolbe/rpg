import { describe, expect, test } from 'vitest'

import type { InstanceView } from '../protocol/generated/InstanceView.ts'
import type { NodeView } from '../protocol/generated/NodeView.ts'
import {
  arrowBetween,
  monstersAround,
  neighborToward,
  neighborsOf,
  walkableFrom,
} from './map-nav.ts'

function node(id: string, x: number, y: number): NodeView {
  return { id, x, y, fog: 'explored', kind: { type: 'path' }, label: null, closed: false }
}

const instance: InstanceView = {
  id: 'test',
  region: 'land',
  terrain: 'fields',
  nodes: [
    node('center', 500, 500),
    node('north', 520, 200),
    node('east', 800, 450),
    node('south-west', 300, 750),
    node('locked', 200, 500),
  ],
  trails: [
    { a: 'center', b: 'north', open: true, wild: false },
    { a: 'east', b: 'center', open: true, wild: true },
    { a: 'center', b: 'south-west', open: true, wild: false },
    { a: 'center', b: 'locked', open: false, wild: true },
  ],
}

describe('neighborsOf', () => {
  test('lists nodes across every trail, both ways, closed ones too', () => {
    expect(neighborsOf(instance, 'center').map((n) => n.id)).toEqual([
      'north',
      'east',
      'south-west',
      'locked',
    ])
  })
})

describe('neighborToward', () => {
  test('picks the neighbor most in the pressed direction', () => {
    expect(neighborToward(instance, 'center', 'up')?.id).toBe('north')
    expect(neighborToward(instance, 'center', 'right')?.id).toBe('east')
    expect(neighborToward(instance, 'center', 'down')?.id).toBe('south-west')
  })

  test('reaches a closed trail too (trying it tells why), and nothing where no trail goes', () => {
    expect(neighborToward(instance, 'center', 'left')?.id).toBe('locked')
    expect(neighborToward(instance, 'north', 'up')).toBeNull()
  })
})

describe('walkableFrom', () => {
  test('lists the neighbors clockwise from up', () => {
    expect(walkableFrom(instance, 'center').map((n) => n.id)).toEqual([
      'north',
      'east',
      'south-west',
      'locked',
    ])
  })

  test('leaves out a neighbor behind a barrier', () => {
    const walled: InstanceView = {
      ...instance,
      nodes: instance.nodes.map((n) => (n.id === 'east' ? { ...n, fog: 'barrier' } : n)),
    }
    expect(walkableFrom(walled, 'center').map((n) => n.id)).toEqual([
      'north',
      'south-west',
      'locked',
    ])
  })
})

describe('arrowBetween', () => {
  test('points the way on screen', () => {
    const [center, north, east, southWest] = instance.nodes
    if (!center || !north || !east || !southWest) throw new Error('fixture')
    expect(arrowBetween(center, north)).toBe('↑')
    expect(arrowBetween(center, east)).toBe('→')
    expect(arrowBetween(center, southWest)).toBe('↙')
  })
})

describe('monstersAround', () => {
  test('counts only open trails with monsters touching the node', () => {
    expect(monstersAround(instance, 'east')).toBe(true)
    expect(monstersAround(instance, 'north')).toBe(false)
    expect(monstersAround(instance, 'locked')).toBe(false)
  })
})
