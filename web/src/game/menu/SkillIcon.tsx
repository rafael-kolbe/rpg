import { GiPadlock } from 'react-icons/gi'

import type { WikiSkill } from '../../protocol/generated/WikiSkill.ts'
import { classNames } from '../../utils/class-names.ts'
import { SKILL_ICONS } from './skill-icons.ts'

/**
 * A skill's icon: its own drawing on the color of its element
 * (neutral when it has none), on white for a passive. A skill not learned
 * yet is drawn locked: dark, grey and padlocked.
 */
export function SkillIcon({ skill, learned }: { skill: WikiSkill; learned: boolean }) {
  const Drawing = SKILL_ICONS[skill.id]
  const tone = skill.kind === 'passive' ? 'passive' : (skill.element ?? 'neutral')
  return (
    <span
      className={classNames('skill-icon', !learned && 'skill-icon--locked')}
      data-tone={tone}
      aria-hidden="true"
    >
      {Drawing !== undefined && <Drawing />}
      {!learned && <GiPadlock className="skill-icon__lock" />}
    </span>
  )
}
