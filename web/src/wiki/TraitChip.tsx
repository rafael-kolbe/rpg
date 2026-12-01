import type { WikiLevelOption } from '../protocol/generated/WikiLevelOption.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { choiceTrait, optionTag, optionText, traitFamily } from './skill-text.ts'
import { TraitIcon } from './TraitIcon.tsx'

/**
 * One choice of a skill's level: its icon and short tag, and its numbers on
 * hover (or keyboard focus).
 */
export function TraitChip({
  skill,
  option,
  level,
}: {
  skill: WikiSkill
  option: WikiLevelOption
  /** Which level it belongs to, from 0. */
  level: number
}) {
  const { t } = useTranslation()
  const family = traitFamily(choiceTrait(skill, option, level), skill.heals)
  return (
    <span
      className={`wk-trait wk-trait--${family}`}
      tabIndex={0}
      data-testid={`wiki-trait-${skill.id}-${option.trait}`}
    >
      <TraitIcon family={family} />
      <span>{optionTag(t, skill, option, level)}</span>
      <span className="wk-trait__tip" role="tooltip">
        {optionText(t, skill, option, level)}
      </span>
    </span>
  )
}
