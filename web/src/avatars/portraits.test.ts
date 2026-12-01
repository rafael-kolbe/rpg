import { describe, expect, test } from 'vitest'

import content from '../../../locales/en-US/content.ftl?raw'
import story from '../../../locales/en-US/story.ftl?raw'
import { drawnPortraits } from './portraits.ts'

/** Every name a portrait can stand for: heroes, monsters, NPCs, sandbox fighters. */
const names = [content, story].flatMap((text) =>
  [...text.matchAll(/^((?:hero|monster|npc|sandbox)-[a-z0-9-]+) =/gm)].map((m) => m[1]),
)

describe('portraits', () => {
  test('draws everyone who has a name', () => {
    const drawn = drawnPortraits()
    expect(names.filter((name) => !drawn.includes(name ?? ''))).toEqual([])
  })

  test('draws no one without a name', () => {
    expect(drawnPortraits().filter((name) => !names.includes(name))).toEqual([])
  })
})
