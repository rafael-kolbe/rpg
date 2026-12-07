/**
 * The game's audio output: one Web Audio context, with a bus for the music
 * (and the ambience under it) and one for the sound effects, each at the
 * volume the player chose in Config.
 */
import { type Bus, storedVolume } from './volume.ts'

/** Loudness of everything together, under full scale: effects and music overlap. */
const MASTER_GAIN = 0.8

interface Output {
  ctx: AudioContext
  buses: Record<Bus, GainNode>
}

let output: Output | null = null

/**
 * The shared output, created on first use; null where Web Audio is missing.
 * Browsers keep the context suspended until the player interacts with the
 * page, so it resumes on the first key or pointer press.
 */
export function audioOutput(): Output | null {
  if (typeof AudioContext === 'undefined') return null
  if (output === null) {
    const ctx = new AudioContext()
    const master = ctx.createGain()
    master.gain.value = MASTER_GAIN
    master.connect(ctx.destination)
    const bus = (name: Bus) => {
      const gain = ctx.createGain()
      gain.gain.value = storedVolume(name) / 100
      gain.connect(master)
      return gain
    }
    output = { ctx, buses: { music: bus('music'), effects: bus('effects') } }
    const resume = () => void ctx.resume()
    window.addEventListener('pointerdown', resume, { once: true })
    window.addEventListener('keydown', resume, { once: true })
  }
  return output
}

/** Sets a bus's volume now (0–100), if the output exists yet; it reads the stored one when created. */
export function applyVolume(bus: Bus, percent: number): void {
  const gain = output?.buses[bus].gain
  if (gain === undefined || output === null) return
  gain.setTargetAtTime(percent / 100, output.ctx.currentTime, 0.05)
}

const buffers = new Map<string, Promise<AudioBuffer | null>>()

/** An audio file, fetched and decoded once; null when it cannot be (missing, unsupported). */
export function loadBuffer(url: string): Promise<AudioBuffer | null> {
  const cached = buffers.get(url)
  if (cached !== undefined) return cached
  const target = audioOutput()
  if (target === null) return Promise.resolve(null)
  const loading = fetch(url)
    .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error(url))))
    .then((bytes) => target.ctx.decodeAudioData(bytes))
    .catch(() => {
      // A failed load may be passing (offline); the next play tries again.
      buffers.delete(url)
      return null
    })
  buffers.set(url, loading)
  return loading
}
