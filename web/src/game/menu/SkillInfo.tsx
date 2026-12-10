import type { HeroView } from '../../protocol/generated/HeroView.ts'
import type { WikiSkill } from '../../protocol/generated/WikiSkill.ts'
import { powerOf } from '../../battle/commands.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { classNames } from '../../utils/class-names.ts'
import {
  choiceTrait,
  optionTag,
  optionText,
  skillNumbersAt,
  traitExtras,
  traitFamily,
} from '../../wiki/skill-text.ts'
import { StatLines } from '../../ui/StatLines.tsx'
import { TraitIcon } from '../../wiki/TraitIcon.tsx'

interface Props {
  skill: WikiSkill
  hero: HeroView
  /** The options taken at each level, the staged ones included. */
  picks: number[]
  /** Whether the next level can be staged now (points, prerequisites). */
  open: boolean
  /** Which option of the next level the keyboard points at. */
  cursor: number | null
  onStage: (pick: number) => void
  /** Whether this skill's prerequisites are lit in the tree now. */
  needsShown: boolean
  onShowNeeds: () => void
}

/**
 * What a skill does: its name and kind, MP in the corner, its description,
 * and its five levels with their choices (the ones taken marked, the next
 * level's to choose from). A skill with prerequisites offers to show them in
 * the tree.
 */
export function SkillInfo({
  skill,
  hero,
  picks,
  open,
  cursor,
  onStage,
  needsShown,
  onShowNeeds,
}: Props) {
  const { t, lines } = useTranslation()
  const level = picks.length
  const known = hero.skills[skill.id]?.length ?? 0
  // The numbers at the level reached, staged choices included; level 1's
  // before the skill is learned.
  const numbers = skillNumbersAt(skill, level === 0 ? [0] : picks)
  const power = powerOf(t, numbers)
  const mpCost = numbers.mp ?? skill.mpCost
  return (
    <div className="skill-info" data-testid={`skill-info-${skill.id}`}>
      <header className="skill-info__head">
        <b>{t(`skill-${skill.id}`)}</b>
        <small>{t(`ui-wiki-skill-kind-${skill.kind}`)}</small>
        {(mpCost > 0 || power !== undefined) && (
          <span className="skill-info__mp">
            {[mpCost > 0 ? t('ui-mp-short', { cost: mpCost }) : undefined, power]
              .filter((part) => part !== undefined)
              .join(' · ')}
          </span>
        )}
      </header>
      <p className="skill-info__about">{t(`skill-${skill.id}.description`)}</p>
      <StatLines
        lines={[
          ...lines(`skill-${skill.id}.stats`, numbers),
          ...Object.entries(traitExtras(skill, picks)).map(([name, value]) =>
            t(`ui-modifier-${name}`, { value: `+${value}` }),
          ),
        ]}
        testId="skill-stats"
      />
      {skill.requires.length > 0 && (
        <Button onClick={onShowNeeds} testId="skill-show-needs">
          {t(needsShown ? 'ui-skills-hide-needs' : 'ui-skills-show-needs')}
        </Button>
      )}
      <table className="skill-info__levels">
        <tbody>
          {skill.levels.map((options, index) => {
            const taken = picks[index]
            const isNext = index === level
            return (
              <tr
                key={index}
                className={classNames(
                  index < known && 'skill-info__row--known',
                  index >= known && index < level && 'skill-info__row--staged',
                  isNext && 'skill-info__row--next',
                )}
              >
                <th>{t('ui-wiki-skill-level', { level: index + 1 })}</th>
                <td className="skill-info__cost">
                  {t('ui-wiki-skill-cost', { points: skill.costs[index] ?? 0 })}
                </td>
                <td className="skill-info__choices">
                  {options.map((option, pick) => {
                    const family = traitFamily(choiceTrait(skill, option, index), skill.heals)
                    const chosen = taken === pick
                    const choosable = isNext && open
                    return (
                      <button
                        key={option.trait}
                        type="button"
                        className={classNames(
                          'trait-choice',
                          chosen && 'trait-choice--taken',
                          isNext && cursor === pick && 'trait-choice--cursor',
                        )}
                        disabled={!choosable}
                        title={optionText(t, skill, option, index)}
                        onClick={() => onStage(pick)}
                        data-testid={`skill-choice-${skill.id}-${index}-${pick}`}
                      >
                        <TraitIcon family={family} /> {optionTag(t, skill, option, index)}
                      </button>
                    )
                  })}
                </td>
              </tr>
            )
          })}
        </tbody>
      </table>
    </div>
  )
}
