/**
 * The battle's sound effects: one file each in `public/sfx/`, rendered from
 * `audio/effects.json` with a SoundFont (`make sounds`). Each file is scaled
 * to full; `LOUDNESS` sets how loud it plays among the others.
 */
import { audioOutput, loadBuffer } from './output.ts'

/** How loud each sound plays (0–1). */
const LOUDNESS = {
  hit: 0.8,
  critical: 0.9,
  miss: 0.5,
  fire: 0.7,
  ice: 0.6,
  lightning: 0.7,
  earth: 0.75,
  water: 0.6,
  wind: 0.55,
  gravity: 0.7,
  lava: 0.7,
  shadow: 0.6,
  holy: 0.6,
  dark: 0.65,
  ghost: 0.55,
  life: 0.6,
  plasma: 0.6,
  death: 0.7,
  poison: 0.55,
  heal: 0.55,
  mp: 0.5,
  weak: 0.5,
  resist: 0.5,
  immune: 0.55,
  revive: 0.6,
  cure: 0.5,
  status: 0.5,
  guard: 0.6,
  item: 0.5,
  knockout: 0.7,
  command: 0.35,
  victory: 0.7,
  defeat: 0.65,
} satisfies Record<string, number>

/** Name of a battle sound. */
export type SoundName = keyof typeof LOUDNESS

/** Every battle sound's name. */
export const SOUND_NAMES = Object.keys(LOUDNESS) as SoundName[]

/** Where a sound effect's file is served. */
function soundUrl(name: string): string {
  return `/sfx/${name}.ogg`
}

/** Plays a sound now (once loaded); silently nothing where Web Audio is missing. */
export function playSound(name: SoundName): void {
  void loadBuffer(soundUrl(name)).then((buffer) => {
    const target = audioOutput()
    if (buffer === null || target === null) return
    const source = target.ctx.createBufferSource()
    source.buffer = buffer
    const gain = target.ctx.createGain()
    gain.gain.value = LOUDNESS[name]
    source.connect(gain).connect(target.buses.effects)
    source.start()
  })
}

/** Loads every sound ahead, so the first blow of a battle is not late. */
export function preloadSounds(): void {
  for (const name of SOUND_NAMES) void loadBuffer(soundUrl(name))
}
