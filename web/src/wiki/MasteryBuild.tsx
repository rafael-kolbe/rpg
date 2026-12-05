import type { WikiClass } from '../protocol/generated/WikiClass.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { optionTag } from './skill-text.ts'

/** Each skill learned and the option chosen at each level it reached. */
type Build = Record<string, number[]>

interface Props {
  tree: WikiClass
  build: Build
  onChange: (build: Build) => void
}

/**
 * A Mastery build, as the game raises one: each skill of the class's tree
 * at a level (0 for not learned) and, where a level offers a choice, the
 * option taken. By path, each folded until opened.
 */
export function MasteryBuild({ tree, build, onChange }: Props) {
  const { t } = useTranslation()
  const setLevel = (skill: WikiSkill, level: number) => {
    const picks = build[skill.id] ?? []
    const next = { ...build }
    if (level === 0) delete next[skill.id]
    else next[skill.id] = Array.from({ length: level }, (_, i) => picks[i] ?? 0)
    onChange(next)
  }
  const setPick = (skill: WikiSkill, level: number, pick: number) => {
    const picks = [...(build[skill.id] ?? [])]
    picks[level] = pick
    onChange({ ...build, [skill.id]: picks })
  }
  return (
    <div className="wk-calc__mastery" data-testid="calc-mastery">
      {tree.paths.map((path) => {
        const skills = tree.skills.filter((s) => s.path === path)
        const learned = skills.filter((s) => (build[s.id]?.length ?? 0) > 0).length
        return (
          <details key={path}>
            <summary data-testid={`calc-path-${path}`}>
              {t(`ui-wiki-path-${path}`)}{' '}
              <span className="wk-muted">
                {t('ui-calc-learned', { learned, skills: skills.length })}
              </span>
            </summary>
            {skills.map((skill) => {
              const picks = build[skill.id] ?? []
              return (
                <div key={skill.id} className="wk-calc__skill">
                  <span>{t(`skill-${skill.id}`)}</span>
                  <select
                    value={picks.length}
                    onChange={(e) => setLevel(skill, Number(e.target.value))}
                    aria-label={t('ui-calc-skill-level', { skill: t(`skill-${skill.id}`) })}
                    data-testid={`calc-skill-level-${skill.id}`}
                  >
                    {[0, 1, 2, 3, 4, 5].map((n) => (
                      <option key={n} value={n}>
                        {n === 0 ? t('ui-calc-none') : t('ui-calc-level-short', { level: n })}
                      </option>
                    ))}
                  </select>
                  {picks.map((pick, level) => {
                    const options = skill.levels[level] ?? []
                    if (options.length < 2) return null
                    return (
                      <select
                        key={level}
                        value={pick}
                        onChange={(e) => setPick(skill, level, Number(e.target.value))}
                        aria-label={t('ui-calc-level-short', { level: level + 1 })}
                      >
                        {options.map((option, index) => (
                          <option key={option.trait} value={index}>
                            {t('ui-calc-level-short', { level: level + 1 })}{' '}
                            {optionTag(t, skill, option, level)}
                          </option>
                        ))}
                      </select>
                    )
                  })}
                </div>
              )
            })}
          </details>
        )
      })}
    </div>
  )
}
