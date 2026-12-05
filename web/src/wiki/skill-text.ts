import type { I18nContextValue } from '../i18n/i18n-context.ts'
import type { Trait } from '../protocol/generated/Trait.ts'
import type { WikiLevelOption } from '../protocol/generated/WikiLevelOption.ts'
import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'

const HEALING = { damage: 'heal', more_damage: 'more_heal', most_damage: 'most_heal' } as const

/** The skill's parts a choice's text reads. */
type Skill = Pick<WikiSkill, 'id' | 'kind' | 'heals' | 'levels'>

/**
 * How a choice reads: its trait, except that a passive's first level is
 * where it is learned (its levels are all effect steps).
 */
export function choiceTrait(skill: Skill, option: WikiLevelOption, level: number): Trait {
  return skill.kind === 'passive' && level === 0 ? 'unlock' : option.trait
}

/**
 * A choice's short tag (`+dmg`, `−MP`): a healing skill's damage steps are
 * tagged as healing.
 */
export function optionTag(
  t: I18nContextValue['t'],
  skill: Skill,
  option: WikiLevelOption,
  level: number,
): string {
  const trait = choiceTrait(skill, option, level)
  const healing = skill.heals && trait in HEALING
  const tag = healing ? HEALING[trait as keyof typeof HEALING] : trait
  return t(`ui-wiki-trait-tag-${tag}`)
}

/**
 * A passive's step at `level`: what it adds over the level before (its
 * levels hold the totals).
 */
function passiveStep(skill: Skill, level: number, numbers: Record<string, number>) {
  const before = skill.levels[level - 1]?.[0]?.numbers ?? {}
  return Object.fromEntries(
    Object.entries(numbers).map(([name, value]) => [name, value - (before[name] ?? 0)]),
  )
}

/**
 * A choice's numbers (`+9 power`), for its tooltip. Level 1 only says the
 * skill is learned: what it does is the skill's description. A passive's
 * later level: the step it adds, through the skill's own `.effect` message,
 * as is an active's +effect.
 */
export function optionText(
  t: I18nContextValue['t'],
  skill: Skill,
  option: WikiLevelOption,
  level: number,
): string {
  const numbers = option.numbers
  if (choiceTrait(skill, option, level) === 'unlock') return t('ui-wiki-trait-unlock')
  if (skill.kind === 'passive') {
    return t(`skill-${skill.id}.effect`, passiveStep(skill, level, numbers))
  }
  if (option.trait === 'effect' || option.trait === 'more_effect') {
    return t(`skill-${skill.id}.effect`, numbers)
  }
  return t(`ui-wiki-trait-${option.trait}`, numbers)
}

/**
 * A skill's facts under its description: a technic's or spell's power at
 * level 1 (when it has any) and MP. A passive has none: its description
 * holds its numbers.
 */
export function skillFacts(t: I18nContextValue['t'], skill: Skill): string[] {
  const numbers = skill.levels[0]?.[0]?.numbers ?? {}
  if (skill.kind === 'passive') return []
  const power = numbers.power ?? 0
  return [
    ...(power > 0 ? [t('ui-wiki-skill-power', { power })] : []),
    t('ui-wiki-skill-mp', { mp: numbers.mp ?? 0 }),
  ]
}

/** The kinds of choice a level offers, for their icon and color. */
export type TraitFamily =
  | 'unlock'
  | 'damage'
  | 'heal'
  | 'effect'
  | 'status'
  | 'duration'
  | 'target'
  | 'hit'
  | 'critical'
  | 'echo'
  | 'mp'

const FAMILY: Record<Trait, TraitFamily> = {
  unlock: 'unlock',
  damage: 'damage',
  more_damage: 'damage',
  most_damage: 'damage',
  effect: 'effect',
  more_effect: 'effect',
  status: 'status',
  more_status: 'status',
  duration: 'duration',
  more_duration: 'duration',
  target: 'target',
  more_target: 'target',
  hit: 'hit',
  more_hits: 'hit',
  critical: 'critical',
  more_critical: 'critical',
  echo: 'echo',
  more_echo: 'echo',
  less_mp: 'mp',
  much_less_mp: 'mp',
}

/** The family of a choice: a healing skill's damage steps are healing. */
export function traitFamily(trait: Trait, heals: boolean): TraitFamily {
  const family = FAMILY[trait]
  return family === 'damage' && heals ? 'heal' : family
}
