/**
 * Uppercase initials of the first words of `name`, up to `count` letters,
 * accents dropped. Words split on whitespace and hyphens; the lowercase ones
 * (connectives such as "of", "da", "de") are skipped unless every word is
 * lowercase.
 *
 * @example
 * initialsOf('Forest Wolf') // → 'FW'
 * initialsOf('Lobo da Floresta') // → 'LF'
 * initialsOf('Caranguejo-de-Pedra') // → 'CP'
 * initialsOf('Gosma Ácida') // → 'GA'
 * initialsOf('  slime ') // → 'S'
 */
export function initialsOf(name: string, count = 2): string {
  const words = name.split(/[\s-]+/).filter((word) => word.length > 0)
  const named = words.filter((word) => word.charAt(0) !== word.charAt(0).toLowerCase())
  return (named.length > 0 ? named : words)
    .slice(0, count)
    .map((word) => word.charAt(0).normalize('NFD').charAt(0).toUpperCase())
    .join('')
}
