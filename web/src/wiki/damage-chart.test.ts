import { describe, expect, test } from 'vitest'

import { averageOf, axisOf, CHART, levelAt, xOf, yOf } from './damage-chart.ts'

describe('damage chart', () => {
  test('the average sits between the rolls', () => {
    expect(averageOf({ level: 1, min: 85, max: 115, hitPercent: null })).toBe(100)
  })

  test('the axis rounds up to a step of 1, 2 or 5 times a power of ten', () => {
    expect(axisOf(1234)).toEqual({ top: 1500, ticks: [0, 500, 1000, 1500] })
    expect(axisOf(870)).toEqual({ top: 1000, ticks: [0, 200, 400, 600, 800, 1000] })
    expect(axisOf(90).top).toBe(100)
    expect(axisOf(0).top).toBe(10)
  })

  test('levels run across and damage up the plot', () => {
    expect(xOf(1)).toBe(CHART.left)
    expect(xOf(99)).toBe(CHART.width - CHART.right)
    expect(yOf(0, 100)).toBe(CHART.height - CHART.bottom)
    expect(yOf(100, 100)).toBe(CHART.top)
    expect(levelAt(xOf(50))).toBe(50)
    expect(levelAt(-10)).toBe(1)
  })
})
