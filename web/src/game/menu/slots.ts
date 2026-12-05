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

/**
 * A piece's numbers, in the order every screen lists them: the four main
 * ones first.
 */
export const PIECE_STATS = [
  'attack',
  'magicAttack',
  'defense',
  'magicDefense',
  'evasion',
  'criticalChance',
  'accuracy',
  'precision',
  'criticalDamage',
  'strength',
  'dexterity',
  'agility',
  'vitality',
  'magic',
  'spirit',
  'luck',
  'hpPercent',
  'mpPercent',
] as const
