import { FluentBundle, FluentResource, type FluentVariable } from '@fluent/bundle'

/** Languages the player can pick in the settings. The first one is the default. */
export const LOCALES = ['en-US', 'pt-BR'] as const

export type Locale = (typeof LOCALES)[number]

export const DEFAULT_LOCALE: Locale = 'en-US'

export type TranslationArgs = Record<string, FluentVariable>

export function isLocale(value: string): value is Locale {
  return (LOCALES as readonly string[]).includes(value)
}

// Every .ftl file under the repository's locales/<locale>/ directory, bundled
// as raw text. `make check` guarantees every locale defines the same messages.
const sources = import.meta.glob<string>('../../../locales/*/*.ftl', {
  query: '?raw',
  import: 'default',
  eager: true,
})

function buildBundle(locale: Locale): FluentBundle {
  const bundle = new FluentBundle(locale)
  for (const [path, source] of Object.entries(sources)) {
    if (!path.includes(`/locales/${locale}/`)) continue
    const errors = bundle.addResource(new FluentResource(source))
    for (const error of errors) console.error(`[i18n] ${path}: ${error.message}`)
  }
  return bundle
}

const bundles: Record<Locale, FluentBundle> = {
  'en-US': buildBundle('en-US'),
  'pt-BR': buildBundle('pt-BR'),
}

/**
 * Formats message `id` in `locale`; `id.attribute` formats one of its
 * attributes (`action-fire.description`). A missing message renders as its
 * id, so it is visible on screen instead of silently blank.
 */
export function translate(locale: Locale, id: string, args?: TranslationArgs): string {
  return format(locale, id, args) ?? id
}

/**
 * The lines of message `id` (one fact per line, as a skill's `.stats`), or
 * none when it has no such message: not every action has stats.
 */
export function translateLines(locale: Locale, id: string, args?: TranslationArgs): string[] {
  const text = format(locale, id, args, false)
  if (text === undefined) return []
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
}

function format(
  locale: Locale,
  id: string,
  args: TranslationArgs | undefined,
  required = true,
): string | undefined {
  const bundle = bundles[locale]
  const [messageId = id, attribute] = id.split('.', 2)
  const message = bundle.getMessage(messageId)
  const pattern = attribute === undefined ? message?.value : message?.attributes[attribute]
  if (pattern == null) {
    if (required) console.error(`[i18n] missing message "${id}" for ${locale}`)
    return undefined
  }
  const errors: Error[] = []
  const text = bundle.formatPattern(pattern, args ?? null, errors)
  for (const error of errors) console.error(`[i18n] "${id}" (${locale}): ${error.message}`)
  return text
}
