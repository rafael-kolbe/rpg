import { useState } from 'react'

import type { WikiClass } from '../protocol/generated/WikiClass.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { classNames } from '../utils/class-names.ts'

/**
 * A class's Mastery Tree as one grid per path, without lines: each skill's
 * card sits where the tree puts it. Pointing at a card (mouse or keyboard
 * focus) lights the skills it needs (in any path),
 * each with the level asked, and the skills it opens, and fades the rest.
 * A card links to the skill's details below.
 */
export function SkillGrid({ tree }: { tree: WikiClass }) {
  const { t } = useTranslation()
  const [active, setActive] = useState<string | null>(null)
  const focused = tree.skills.find((skill) => skill.id === active)
  const neededLevel = new Map(focused?.requires.map((r) => [r.skill, r.level]))
  const opens = new Set(
    tree.skills.filter((s) => s.requires.some((r) => r.skill === active)).map((s) => s.id),
  )
  const columns = Math.max(0, ...tree.skills.map((s) => s.at[0])) + 1
  return (
    <>
      <p className="wk-muted">{t('ui-wiki-tree-hint')}</p>
      <div
        className={classNames('wk-grid', active !== null && 'wk-grid--focused')}
        data-testid="wiki-tree"
        onMouseLeave={() => setActive(null)}
      >
        {tree.paths.map((path) => {
          const skills = tree.skills.filter((s) => s.path === path)
          const top = Math.min(...skills.map((s) => s.at[1]))
          return (
            <section key={path} className="wk-grid__path">
              <h3>{t(`ui-wiki-path-${path}`)}</h3>
              <div
                className="wk-grid__cells"
                style={{ gridTemplateColumns: `repeat(${columns}, minmax(150px, 1fr))` }}
              >
                {skills.map((skill) => (
                  <SkillCard
                    key={skill.id}
                    skill={skill}
                    cell={[skill.at[0] + 1, skill.at[1] - top + 1]}
                    state={
                      skill.id === active
                        ? 'active'
                        : neededLevel.has(skill.id)
                          ? 'needed'
                          : opens.has(skill.id)
                            ? 'opens'
                            : null
                    }
                    neededLevel={neededLevel.get(skill.id)}
                    onPoint={setActive}
                  />
                ))}
              </div>
            </section>
          )
        })}
      </div>
    </>
  )
}

/** One skill's card: its name and kind. */
function SkillCard({
  skill,
  cell,
  state,
  neededLevel,
  onPoint,
}: {
  skill: WikiSkill
  /** Grid column and row, from 1. */
  cell: [number, number]
  /** How the card stands to the one pointed at. */
  state: 'active' | 'needed' | 'opens' | null
  neededLevel: number | undefined
  onPoint: (id: string | null) => void
}) {
  const { t } = useTranslation()
  return (
    <a
      href={`#skill-${skill.id}`}
      className={classNames(
        'wk-card',
        `wk-card--${skill.kind}`,
        skill.core && 'wk-card--core',
        state !== null && `wk-card--${state}`,
      )}
      style={{ gridColumn: cell[0], gridRow: cell[1] }}
      onMouseEnter={() => onPoint(skill.id)}
      onFocus={() => onPoint(skill.id)}
      onBlur={() => onPoint(null)}
      data-testid={`wiki-tree-${skill.id}`}
    >
      <span className="wk-card__name">{t(`skill-${skill.id}`)}</span>
      <small className="wk-card__kind">{t(`ui-wiki-skill-kind-${skill.kind}`)}</small>
      {state === 'needed' && neededLevel !== undefined && (
        <span className="wk-card__badge">{t('ui-wiki-skill-level', { level: neededLevel })}</span>
      )}
      {state === 'opens' && <span className="wk-card__badge">{t('ui-wiki-tree-opens')}</span>}
    </a>
  )
}
