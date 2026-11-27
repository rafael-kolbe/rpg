/** How likely a drop is, by its chance: a band of the wiki's loot table. */
export type DropBand = 'common' | 'uncommon' | 'semi_rare' | 'rare' | 'very_rare'

/**
 * The band of a drop chance in basis points (1 = 0.01%): 30%+ common, 15%+
 * uncommon, 5%+ semi-rare, 2%+ rare, below that very rare. Not the item's
 * own rarity (Common to Unique), which is its color.
 *
 * @example
 * dropBandOf(5000) // → 'common'
 * dropBandOf(5) // → 'very_rare'
 */
export function dropBandOf(basisPoints: number): DropBand {
  if (basisPoints >= 3000) return 'common'
  if (basisPoints >= 1500) return 'uncommon'
  if (basisPoints >= 500) return 'semi_rare'
  if (basisPoints >= 200) return 'rare'
  return 'very_rare'
}
