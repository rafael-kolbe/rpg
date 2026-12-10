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

/** What each trait adds to an active skill's numbers, as the server applies it. */
const ADDS: Partial<Record<Trait, readonly string[]>> = {
  damage: ['power'],
  more_damage: ['power'],
  most_damage: ['power'],
  target: ['mp'],
  more_target: ['mp'],
  hit: ['hits', 'mp'],
  more_hits: ['hits', 'mp'],
  status: ['percent'],
  more_status: ['percent'],
  duration: ['seconds'],
  more_duration: ['seconds'],
}

/**
 * The numbers a skill's description reads with the options in `picks`
 * taken (one per level reached). A passive's levels hold the totals, so its
 * last level is the whole; an active skill starts from its first level and
 * each later choice adds its step, as the server builds the hero's action
 * (`world::mastery::skill_action`): MP cuts and an endless buff's drain take
 * off, a critical or an echo leaves the description alone.
 */
export function skillNumbersAt(
  skill: Pick<WikiSkill, 'kind' | 'levels'>,
  picks: readonly number[],
): Record<string, number> {
  const optionAt = (level: number) => skill.levels[level]?.[picks[level] ?? 0]
  const first = { ...skill.levels[0]?.[0]?.numbers }
  if (skill.kind === 'passive') {
    return { ...first, ...optionAt(picks.length - 1)?.numbers }
  }
  const numbers: Record<string, number> = first
  // An action strikes once unless its first level says otherwise.
  const add = (name: string, value: number) => {
    numbers[name] = Math.max(0, (numbers[name] ?? (name === 'hits' ? 1 : 0)) + value)
  }
  for (let level = 1; level < picks.length; level++) {
    const option = optionAt(level)
    if (option === undefined) continue
    const values = option.numbers
    if (option.trait === 'less_mp' || option.trait === 'much_less_mp') {
      numbers.mp = Math.max(1, (numbers.mp ?? 0) - (values.mp ?? 0))
    } else if (option.trait === 'effect' || option.trait === 'more_effect') {
      for (const [name, value] of Object.entries(values))
        add(name, name === 'drain' ? -value : value)
    } else {
      for (const name of ADDS[option.trait] ?? []) add(name, values[name] ?? 0)
    }
  }
  return numbers
}

/**
 * What the options in `picks` add that a skill's numbers do not show, as
 * the battle names them (`targets`, `critical`, `echo`): more targets, a
 * technic's critical chance, a spell's echo chance.
 */
export function traitExtras(
  skill: Pick<WikiSkill, 'levels'>,
  picks: readonly number[],
): Record<string, number> {
  const extras: Record<string, number> = {}
  const add = (name: string, value: number) => {
    extras[name] = (extras[name] ?? 0) + value
  }
  for (let level = 1; level < picks.length; level++) {
    const option = skill.levels[level]?.[picks[level] ?? 0]
    switch (option?.trait) {
      case 'target':
        add('targets', 1)
        break
      case 'more_target':
        add('targets', 2)
        break
      case 'critical':
      case 'more_critical':
        add('critical', option.numbers.percent ?? 0)
        break
      case 'echo':
      case 'more_echo':
        add('echo', option.numbers.percent ?? 0)
        break
      default:
        break
    }
  }
  return extras
}
