import { useEffect, useState } from 'react'

import type { Attributes } from '../protocol/generated/Attributes.ts'
import type { DamageQuery } from '../protocol/generated/DamageQuery.ts'
import type { DamageReport } from '../protocol/generated/DamageReport.ts'
import type { Slot } from '../protocol/generated/Slot.ts'
import type { Wiki } from '../protocol/generated/Wiki.ts'
import { fetchDamage } from '../api/fetch-damage.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { AgainstTable } from './AgainstTable.tsx'
import { AttributeEditor } from './AttributeEditor.tsx'
import { BlowStepsTable } from './BlowStepsTable.tsx'
import { MasteryBuild } from './MasteryBuild.tsx'
import { TakenTable } from './TakenTable.tsx'
import { monsterLabel } from './monster-name.ts'

const SLOTS: Slot[] = [
  'right_hand',
  'left_hand',
  'head',
  'chest',
  'legs',
  'feet',
  'cape',
  'accessory',
]

/**
 * The damage calculator: a class at a level, its attributes (its own growth
 * or placed by hand), what it wears, its Mastery build and the skill it
 * uses, against a monster (or a plain target). The server answers with the
 * battle's own numbers: the blow step by step, what the monster's attacks do
 * back, and the blow against every monster.
 */
export function DamageCalculator({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  const [query, setQuery] = useState<DamageQuery>(() => ({
    class: wiki.classes[0]?.id ?? 'warrior',
    level: 16,
    attributes: null,
    gear: {},
    skills: {},
    action: null,
    monster: null,
  }))
  const [answer, setAnswer] = useState<DamageReport | null>(null)
  useEffect(() => {
    const controller = new AbortController()
    fetchDamage(query, controller.signal)
      .then(setAnswer)
      .catch(() => {
        // Aborted by a newer query: its answer is on the way.
      })
    return () => controller.abort()
  }, [query])

  const change = (patch: Partial<DamageQuery>) => setQuery((q) => ({ ...q, ...patch }))
  const tree = wiki.classes.find((c) => c.id === query.class)
  // The skills it can strike with: the build's, that deal damage.
  const usable = (tree?.skills ?? []).filter(
    (s) => s.kind !== 'passive' && !s.heals && (query.skills[s.id]?.length ?? 0) > 0,
  )
  const build = answer?.build ?? null
  const blow = answer?.blow ?? null
  const hp = answer?.monsterHp ?? null
  return (
    <article className="wk-calc" data-testid="damage-calculator">
      <h1>{t('ui-wiki-section-calculator')}</h1>
      <p className="wk-muted">{t('ui-calc-about')}</p>
      <div className="wk-calc__form">
        <label>
          <span>{t('ui-calc-class')}</span>
          <select
            value={query.class}
            onChange={(e) =>
              change({
                class: e.target.value,
                gear: {},
                skills: {},
                action: null,
                attributes: null,
              })
            }
            data-testid="calc-class"
          >
            {wiki.classes.map((c) => (
              <option key={c.id} value={c.id}>
                {t(`class-${c.id}`)}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{t('ui-calc-level')}</span>
          <input
            type="number"
            min={1}
            max={99}
            value={query.level}
            onChange={(e) =>
              change({
                level: Math.min(99, Math.max(1, Number(e.target.value) || 1)),
                attributes: null,
              })
            }
            data-testid="calc-level"
          />
        </label>
        <label>
          <span>{t('ui-calc-monster')}</span>
          <select
            value={query.monster ?? ''}
            onChange={(e) => change({ monster: e.target.value === '' ? null : e.target.value })}
            data-testid="calc-monster"
          >
            <option value="">{t('ui-calc-no-monster')}</option>
            {wiki.monsters.map((m) => (
              <option key={m.id} value={m.id}>
                {t('ui-wiki-monster-level', { name: monsterLabel(t, m), level: m.level })}
              </option>
            ))}
          </select>
        </label>
      </div>
      <h2>{t('ui-calc-gear')}</h2>
      <div className="wk-calc__form">
        {SLOTS.map((slot) => {
          const fits = wiki.equipment.filter(
            (e) => e.slot === slot && e.classes.includes(query.class),
          )
          if (fits.length === 0) return null
          return (
            <label key={slot}>
              <span>{t(`ui-wiki-slot-${slot}`)}</span>
              <select
                value={query.gear[slot] ?? ''}
                onChange={(e) => {
                  const gear = { ...query.gear }
                  if (e.target.value === '') delete gear[slot]
                  else gear[slot] = e.target.value
                  change({ gear })
                }}
                data-testid={`calc-gear-${slot}`}
              >
                <option value="">{t('ui-calc-none')}</option>
                {fits.map((e) => (
                  <option key={e.id} value={e.id}>
                    {t(`equipment-${e.id}`)}
                  </option>
                ))}
              </select>
            </label>
          )
        })}
      </div>
      <h2>{t('ui-calc-attributes')}</h2>
      <div className="wk-calc__modes" role="group">
        <label>
          <input
            type="radio"
            checked={query.attributes === null}
            onChange={() => change({ attributes: null })}
          />
          {t('ui-calc-attributes-auto')}
        </label>
        <label>
          <input
            type="radio"
            checked={query.attributes !== null}
            onChange={() => build && change({ attributes: build.attributes })}
            data-testid="calc-manual"
          />
          {t('ui-calc-attributes-manual')}
        </label>
      </div>
      {build !== null && query.attributes !== null && (
        <AttributeEditor
          attributes={query.attributes}
          base={build.base}
          points={build.points}
          pointsLeft={build.pointsLeft}
          onChange={(attributes: Attributes) => change({ attributes })}
        />
      )}
      {tree !== undefined && (
        <>
          <h2>{t('ui-calc-mastery')}</h2>
          {build !== null && (
            <p
              className={build.masterySpent > build.masteryPoints ? 'wk-calc__over' : 'wk-muted'}
              data-testid="calc-mastery-spent"
            >
              {t('ui-calc-mastery-spent', {
                spent: build.masterySpent,
                points: build.masteryPoints,
              })}
            </p>
          )}
          <MasteryBuild
            tree={tree}
            build={query.skills}
            onChange={(skills) =>
              change({
                skills,
                action:
                  query.action !== null && (skills[query.action]?.length ?? 0) > 0
                    ? query.action
                    : null,
              })
            }
          />
        </>
      )}
      <div className="wk-calc__form">
        <label>
          <span>{t('ui-calc-skill')}</span>
          <select
            value={query.action ?? ''}
            onChange={(e) => change({ action: e.target.value === '' ? null : e.target.value })}
            data-testid="calc-skill"
          >
            <option value="">{t('ui-calc-basic-attack')}</option>
            {usable.map((s) => (
              <option key={s.id} value={s.id}>
                {t(`skill-${s.id}`)}
              </option>
            ))}
          </select>
        </label>
      </div>
      {build !== null && (
        <dl className="wk-calc__result" data-testid="calc-result">
          <div>
            <dt>{t('ui-wiki-stat-attack')}</dt>
            <dd>{build.attack}</dd>
          </div>
          <div>
            <dt>{t('ui-wiki-stat-magicAttack')}</dt>
            <dd>{build.magicAttack}</dd>
          </div>
          <div>
            <dt>{t('ui-calc-col-hp')}</dt>
            <dd>{build.maxHp}</dd>
          </div>
          <div>
            <dt>{t('ui-wiki-stat-defense')}</dt>
            <dd>{build.defense}</dd>
          </div>
          <div>
            <dt>{t('ui-wiki-stat-magicDefense')}</dt>
            <dd>{build.magicDefense}</dd>
          </div>
        </dl>
      )}
      {answer?.problem != null && (
        <p className="wk-calc__over">{t(`ui-calc-problem-${answer.problem}`)}</p>
      )}
      {blow !== null && (
        <>
          <h2>{t('ui-calc-steps')}</h2>
          <BlowStepsTable steps={blow} hp={hp} />
        </>
      )}
      {build !== null && answer !== null && query.monster !== null && (
        <>
          <h2>{t('ui-calc-taken')}</h2>
          <p className="wk-muted">{t('ui-calc-taken-about', { hp: build.maxHp })}</p>
          <TakenTable taken={answer.taken} hp={build.maxHp} />
        </>
      )}
      {answer !== null && answer.against.length > 0 && (
        <>
          <h2>{t('ui-calc-against')}</h2>
          <AgainstTable against={answer.against} monsters={wiki.monsters} whole={whole} />
        </>
      )}
    </article>
  )
}
