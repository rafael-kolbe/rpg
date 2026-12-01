import type { Slot } from '../../protocol/generated/Slot.ts'

/** Every gear slot, in the order a hero's gear is listed. */
export const SLOTS: readonly Slot[] = [
  'right_hand',
  'left_hand',
  'head',
  'chest',
  'legs',
  'feet',
  'cape',
  'accessory',
]

/** The sizes a weapon's damage is given against, in `vsSize` order. */
export const SIZES = ['small', 'medium', 'large'] as const

/** A piece's numbers, in the order every screen lists them. */
export const PIECE_STATS = [
  'attack',
  'defense',
  'magicDefense',
  'evasion',
  'criticalChance',
  'accuracy',
] as const
