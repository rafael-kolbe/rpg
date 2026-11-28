import { describe, expect, test } from 'vitest'

import { parseWikiPath, wikiHref } from './wiki-route.ts'

describe('parseWikiPath', () => {
  test('reads the wiki, a section and an entry', () => {
    expect(parseWikiPath('/wiki')).toEqual({ whole: false, section: 'monsters', id: null })
    expect(parseWikiPath('/sandbox/wiki/items')).toEqual({
      whole: true,
      section: 'items',
      id: null,
    })
    expect(parseWikiPath('/wiki/monsters/silver-harpy/')).toEqual({
      whole: false,
      section: 'monsters',
      id: 'silver-harpy',
    })
  })

  test('leaves other paths and unknown sections alone', () => {
    expect(parseWikiPath('/sandbox')).toBeNull()
    expect(parseWikiPath('/wiki/dragons')).toBeNull()
  })
})

describe('wikiHref', () => {
  test('points into the right wiki', () => {
    expect(wikiHref(true, 'elements')).toBe('/sandbox/wiki/elements')
    expect(wikiHref(false, 'items', 'potion')).toBe('/wiki/items/potion')
  })
})
