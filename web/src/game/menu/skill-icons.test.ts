import { describe, expect, test } from 'vitest'

import treesJson from '../../../../content/world/trees.json?raw'
import { SKILL_ICONS } from './skill-icons.ts'

const trees = JSON.parse(treesJson) as Record<string, { skills: Record<string, unknown> }>
const skills = Object.values(trees).flatMap((tree) => Object.keys(tree.skills))

describe('SKILL_ICONS', () => {
  test('gives every skill of the trees a drawing', () => {
    expect(skills.filter((id) => SKILL_ICONS[id] === undefined)).toEqual([])
  })

  test('gives each skill a drawing of its own', () => {
    const drawings = skills.map((id) => SKILL_ICONS[id])
    expect(new Set(drawings).size).toBe(drawings.length)
  })

  test('names no skill the trees lack', () => {
    expect(Object.keys(SKILL_ICONS).filter((id) => !skills.includes(id))).toEqual([])
  })
})
