import type { SoundName } from '../audio/sounds.ts'
import type { BattleEvent } from '../protocol/generated/BattleEvent.ts'
import type { Catalog } from '../protocol/generated/Catalog.ts'

/**
 * The sounds of one update's events, each at most once so a hit on three
 * targets does not play three times louder. Damage sounds follow the action
 * that caused them: elemental spells by element, everything else a blow;
 * a weak or resisted hit adds its own sound, an immune one sounds only that.
 * Restored HP and MP each sound their own way.
 */
export function soundsOf(events: BattleEvent[], catalog: Catalog): SoundName[] {
  const sounds = new Set<SoundName>()
  let element: SoundName | null = null

  for (const event of events) {
    switch (event.type) {
      case 'action_started': {
        const info = catalog.actions[event.action]
        element = info?.element ?? null
        if (info?.category === 'item') sounds.add('item')
        break
      }
      case 'set_off':
        element = catalog.actions[event.action]?.element ?? null
        break
      case 'damaged':
        // Nothing got through: only the shrug, no blow.
        if (event.affinity === 'immune') {
          sounds.add('immune')
          break
        }
        sounds.add(event.element ?? element ?? (event.critical ? 'critical' : 'hit'))
        if (event.affinity !== null) sounds.add(event.affinity)
        if (event.guarded) sounds.add('guard')
        break
      case 'poison_damaged':
        sounds.add('poison')
        break
      case 'burn_damaged':
        sounds.add(event.affinity === 'immune' ? 'immune' : 'fire')
        break
      case 'missed':
      case 'dodged':
        sounds.add('miss')
        break
      case 'status_resisted':
        sounds.add('resist')
        break
      case 'status_immune':
      case 'element_blocked':
        sounds.add('immune')
        break
      case 'healed':
      case 'regenerated':
        sounds.add('heal')
        break
      case 'mp_restored':
        sounds.add('mp')
        break
      case 'revived':
      case 'summoned':
        sounds.add('revive')
        break
      case 'status_applied':
        sounds.add('status')
        break
      case 'status_removed':
        if (event.reason === 'cured') sounds.add('cure')
        break
      case 'knocked_out':
        sounds.add('knockout')
        break
      case 'command_chosen':
        sounds.add('command')
        break
      case 'battle_ended':
        sounds.add(event.outcome === 'victory' ? 'victory' : 'defeat')
        break
      case 'action_queued':
      case 'action_cancelled':
      case 'action_failed':
        break
    }
  }
  return [...sounds]
}
