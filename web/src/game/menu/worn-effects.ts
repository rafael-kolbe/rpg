import type { EquipmentId } from '../../protocol/generated/EquipmentId.ts'
import type { PieceView } from '../../protocol/generated/PieceView.ts'
import type { SetView } from '../../protocol/generated/SetView.ts'

/** A piece's own numbers, already counted in the hero's battle numbers. */
const MAIN_STATS: readonly string[] = [
  'attack',
  'magicAttack',
  'defense',
  'magicDefense',
  'accuracy',
]

/** Bare hands hit every size alike. */
const BARE_HANDS: [number, number, number] = [100, 100, 100]

/** Everything a hero's worn gear does beyond its main numbers. */
export interface WornEffects {
  /** The weapon's damage against small, medium and large foes, in percent. */
  vsSize: [number, number, number]
  /** The weapon's base hit, in percent; none bare-handed. */
  accuracy: number | null
  /** Every piece's bonus and every whole set's, added up. */
  bonus: Pick<SetView, 'stats' | 'passives' | 'bounties'>
}

/**
 * What `gear` does as a whole: the right-hand weapon's damage by size and
 * base hit, then every piece's bonus numbers (summed by name), passives and
 * bounties, with each set worn whole adding its own.
 *
 * @example
 * wornEffects({ right_hand: 'copper-sword' }, pieces).vsSize // [75, 100, 75]
 */
export function wornEffects(
  gear: Partial<Record<string, EquipmentId>>,
  pieces: Partial<Record<EquipmentId, PieceView>>,
): WornEffects {
  const worn = Object.values(gear).filter((id): id is EquipmentId => id !== undefined)
  const wornPieces = worn.map((id) => pieces[id]).filter((p): p is PieceView => p !== undefined)
  const weapon = gear.right_hand === undefined ? undefined : pieces[gear.right_hand]
  const sets = new Map<string, SetView>()
  for (const piece of wornPieces) {
    const set = piece.set
    if (set !== null && set.pieces.every((id) => worn.includes(id))) sets.set(set.id, set)
  }
  const stats: Record<string, number> = {}
  const add = (name: string, value: number) => {
    stats[name] = (stats[name] ?? 0) + value
  }
  for (const piece of wornPieces) {
    for (const [name, value] of Object.entries(piece.stats)) {
      if (!MAIN_STATS.includes(name)) add(name, value)
    }
  }
  for (const set of sets.values()) {
    for (const [name, value] of Object.entries(set.stats)) add(name, value)
  }
  const sources = [...wornPieces, ...sets.values()]
  return {
    vsSize: weapon?.vsSize ?? BARE_HANDS,
    accuracy: weapon?.stats.accuracy ?? null,
    bonus: {
      stats: Object.fromEntries(Object.entries(stats).filter(([, value]) => value !== 0)),
      passives: sources.flatMap((source) => source.passives),
      bounties: sources.flatMap((source) => source.bounties),
    },
  }
}
