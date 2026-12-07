import { useStoredChoice } from '../ui/use-stored-choice.ts'
import { applyVolume } from './output.ts'
import { type Bus, DEFAULT_VOLUMES, VOLUME_KEYS, VOLUMES, type Volume } from './volume.ts'

/** A bus's volume as Config shows it, and its setter (kept, and heard at once). */
export function useVolume(bus: Bus): [Volume, (volume: Volume) => void] {
  const [volume, setVolume] = useStoredChoice(VOLUME_KEYS[bus], VOLUMES, DEFAULT_VOLUMES[bus])
  const choose = (next: Volume) => {
    setVolume(next)
    applyVolume(bus, Number(next))
  }
  return [volume, choose]
}
