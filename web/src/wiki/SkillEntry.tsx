import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { classNames } from '../utils/class-names.ts'
import { skillFacts } from './skill-text.ts'
import { TraitChip } from './TraitChip.tsx'
import { StatLines } from '../ui/StatLines.tsx'

/**
 * One skill of a class page, as a card: its name with its kind (and a mark
 * for a main skill), its description, its facts (power and MP, or what each
 * level of a passive adds) beside what it needs, and its five levels side by
 * side, each with its cost in points and its choices. Its numbers at level 1
 * stand in green under the description.
 */
export function SkillEntry({ skill }: { skill: WikiSkill }) {
  const { t, lines } = useTranslation()
  const first = skill.levels[0]?.[0]?.numbers ?? {}
  const facts = skillFacts(t, skill)
  return (
    <article className="wk-skillcard" id={`skill-${skill.id}`}>
      <header className="wk-skillcard__head">
        <h4>{t(`skill-${skill.id}`)}</h4>
        <span className={`wk-pill wk-pill--${skill.kind}`}>
          {t(`ui-wiki-skill-kind-${skill.kind}`)}
        </span>
        {skill.core && <span className="wk-pill wk-pill--core">{t('ui-wiki-skill-core')}</span>}
      </header>
      <p className="wk-skillcard__about">{t(`skill-${skill.id}.description`)}</p>
      <StatLines lines={lines(`skill-${skill.id}.stats`, first)} />
      {(facts.length > 0 || skill.requires.length > 0) && (
        <div className="wk-skillcard__facts">
          {facts.map((fact) => (
            <span key={fact} className="wk-fact">
              {fact}
            </span>
          ))}
          {skill.requires.length > 0 && (
            <span className="wk-skillcard__needs">
              <span className="wk-muted">{t('ui-wiki-skill-requires')}</span>
              {skill.requires.map((r) => (
                <a key={r.skill} href={`#skill-${r.skill}`} className="wk-need">
                  {t(`skill-${r.skill}`)} <b>{r.level}</b>
                </a>
              ))}
            </span>
          )}
        </div>
      )}
      <ol className="wk-skillcard__levels">
        {skill.levels.map((options, index) => (
          <li key={index} className={classNames('wk-level', index === 0 && 'wk-level--first')}>
            <div className="wk-level__head">
              <b>{t('ui-wiki-skill-level', { level: index + 1 })}</b>
              <span>{t('ui-wiki-skill-cost', { points: skill.costs[index] ?? 0 })}</span>
            </div>
            <div className="wk-level__choices">
              {options.map((option, pick) => (
                <span key={option.trait} className="wk-level__choice">
                  {pick > 0 && <span className="wk-level__or">{t('ui-wiki-or')}</span>}
                  <TraitChip skill={skill} option={option} level={index} />
                </span>
              ))}
            </div>
          </li>
        ))}
      </ol>
    </article>
  )
}
