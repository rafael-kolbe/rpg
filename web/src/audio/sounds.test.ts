import { describe, expect, it } from 'vitest'

import { SOUND_NAMES } from './sounds.ts'

const rendered = Object.keys(import.meta.glob('../../public/sfx/*')).map((path) =>
  path.replace('../../public/sfx/', ''),
)
const [sheet] = Object.values(
  import.meta.glob<{ effects: Record<string, unknown> }>('../../../audio/effects.json', {
    eager: true,
    import: 'default',
  }),
)

describe('battle sounds', () => {
  it('has every sound written in the effects sheet and rendered', () => {
    for (const name of SOUND_NAMES) {
      expect(sheet?.effects, name).toHaveProperty(name)
      expect(rendered, name).toContain(`${name}.ogg`)
    }
  })

  it('has the rain loop rendered with its loop points', () => {
    expect(sheet?.effects).toHaveProperty('rain')
    expect(rendered).toContain('rain.ogg')
    expect(rendered).toContain('rain.json')
  })
})
