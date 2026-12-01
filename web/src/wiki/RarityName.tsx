import type { Rarity } from '../protocol/generated/Rarity.ts'

/**
 * An item's name in its rarity's color, as a link to its page when it has
 * one.
 */
export function RarityName({
  name,
  rarity,
  href,
}: {
  name: string
  rarity: Rarity
  href?: string
}) {
  const className = `wk-rarity wk-rarity--${rarity}`
  return href === undefined ? (
    <span className={className}>{name}</span>
  ) : (
    <a className={className} href={href}>
      {name}
    </a>
  )
}
