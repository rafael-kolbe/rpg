import type { TranslationArgs } from '../i18n/locales.ts'
import type { WikiMonster } from '../protocol/generated/WikiMonster.ts'

type Translate = (id: string, args?: TranslationArgs) => string

/**
 * A monster's name as plain text, with its wiki note in parentheses when it
 * has one, to tell two of the same name apart (in a select, a search).
 *
 * @example
 * monsterLabel(t, { name: 'monster-plains-water-elemental', tag: 'ui-wiki-tag-campaign' })
 * // → 'Water Elemental (campaign)'
 */
export function monsterLabel(t: Translate, monster: Pick<WikiMonster, 'name' | 'tag'>): string {
  const name = t(monster.name)
  return monster.tag === null ? name : `${name} (${t(monster.tag)})`
}
