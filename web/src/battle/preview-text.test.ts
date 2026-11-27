import { describe, expect, test } from 'vitest'

import { previewText } from './preview-text.ts'

const t = (id: string, args?: Record<string, unknown>) => `${id}${JSON.stringify(args ?? {})}`

describe('previewText', () => {
  test('a dodgeable blow shows its range and the chance to hit', () => {
    const range = t('ui-preview-damage', { min: 59, max: 80 })
    expect(previewText(t, { type: 'damage', min: 59, max: 80, hitPercent: 90 })).toBe(
      t('ui-preview-hit', { range, percent: 90 }),
    )
  })

  test('a fixed amount shows one number', () => {
    expect(previewText(t, { type: 'damage', min: 25, max: 25, hitPercent: null })).toBe(
      t('ui-preview-damage-exact', { amount: 25 }),
    )
  })
})
