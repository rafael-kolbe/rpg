/**
 * The volumes the player picks in Config, per bus, kept in this browser.
 */
import { readStorage } from '../utils/storage.ts'

/** What a volume controls: the music (and ambience) or the sound effects. */
export type Bus = 'music' | 'effects'

/** The volumes offered, in percent. */
export const VOLUMES = ['0', '25', '50', '75', '100'] as const

/** A volume offered, in percent. */
export type Volume = (typeof VOLUMES)[number]

/** Where each bus's volume is kept. */
export const VOLUME_KEYS: Record<Bus, string> = {
  music: 'rpg.musicVolume',
  effects: 'rpg.effectsVolume',
}

/** Until the player picks one: music under the effects. */
export const DEFAULT_VOLUMES: Record<Bus, Volume> = { music: '50', effects: '75' }

/** The volume kept for `bus` (one of {@link VOLUMES}), or its default. */
export function storedVolume(bus: Bus): number {
  const stored = readStorage(VOLUME_KEYS[bus])
  return Number(VOLUMES.find((volume) => volume === stored) ?? DEFAULT_VOLUMES[bus])
}
