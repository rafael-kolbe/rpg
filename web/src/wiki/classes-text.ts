import type { TranslationArgs } from '../i18n/locales.ts'

type Translate = (id: string, args?: TranslationArgs) => string

/**
 * Who may use a piece: "Any" when every class of the game can, else their
 * names; `—` for none.
 *
 * @example
 * classesText(t, ['mage'], 4) // → 'Mage'
 */
export function classesText(t: Translate, classes: string[], allClasses: number): string {
  if (classes.length === 0) return '—'
  if (classes.length >= allClasses) return t('ui-wiki-any-class')
  return classes.map((c) => t(`class-${c}`)).join(', ')
}
