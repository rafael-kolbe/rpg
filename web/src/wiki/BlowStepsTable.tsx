import type { ReactNode } from 'react'

import type { BlowSteps } from '../protocol/generated/BlowSteps.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { usesToFall } from './blow-math.ts'
import { ElementBadge } from './ElementBadge.tsx'

/** A percent step: `×120%`, or nothing when it changes nothing. */
function times(percent: number): string | null {
  return percent === 100 ? null : `×${percent}%`
}

/**
 * One blow, step by step as the battle takes it: Attack and power through
 * the defense, then each percent on top, the roll, and what may come
 * besides (a critical, an echo). Steps that change nothing are left out.
 */
export function BlowStepsTable({ steps, hp }: { steps: BlowSteps; hp: number | null }) {
  const { t } = useTranslation()
  const kind = steps.physical ? '' : 'magic-'
  const rows: [string, ReactNode][] = []
  const add = (key: string, value: ReactNode | null) => {
    if (value !== null) rows.push([key, value])
  }
  add('attack', steps.attack)
  add('power', steps.power)
  add('defense', steps.defense)
  add('after', steps.afterDefense)
  add('bonus', times(steps.bonusPercent))
  add('secondary', times(steps.skillPercent))
  add('unlit', steps.unlit ? '×50%' : null)
  add('size', steps.physical ? `×${steps.sizePercent}%` : null)
  add('weakness', times(steps.weaknessPercent))
  add(
    'element',
    steps.element === null && steps.affinity === null ? null : (
      <>
        <ElementBadge element={steps.element} />{' '}
        {steps.absorbs
          ? t('ui-calc-absorbs', { percent: steps.elementPercent })
          : steps.affinity === null
            ? `×${steps.elementPercent}%`
            : `${t(`ui-popup-${steps.affinity}`)} ×${steps.elementPercent}%`}
      </>
    ),
  )
  add('barrier', steps.barrier ? '×50%' : null)
  add('cut', steps.cutPercent > 0 ? `−${steps.cutPercent}%` : null)
  add(
    'damage',
    steps.immune ? t('ui-popup-immune') : t('ui-calc-range', { min: steps.min, max: steps.max }),
  )
  add('hits', steps.hits > 1 ? `×${steps.hits}` : null)
  add('hit', steps.hitPercent === null ? null : `${steps.hitPercent}%`)
  add('dodge', steps.dodgePercent > 0 ? `−${steps.dodgePercent}%` : null)
  const extra = steps.extra
  if (extra !== null) {
    add(
      extra.echo ? 'echo' : 'critical',
      t('ui-calc-extra', {
        percent: extra.percent,
        damage: extra.damagePercent,
        min: extra.min,
        max: extra.max,
      }),
    )
  }
  if (hp !== null) {
    const uses = usesToFall(hp, steps)
    add('to-fall', uses === null ? t('ui-calc-never') : t('ui-calc-blows', { blows: uses }))
  }
  return (
    <table className="wk-table wk-calc__steps" data-testid="calc-steps">
      <tbody>
        {rows.map(([key, value]) => (
          <tr key={key} data-testid={`calc-step-${key}`}>
            <th>{t(`ui-calc-step-${key === 'attack' || key === 'defense' ? kind + key : key}`)}</th>
            <td>{value}</td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
