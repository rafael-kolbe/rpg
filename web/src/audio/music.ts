/**
 * Looping music: the place's or the battle's (`GameView.music`) and an
 * ambience under it (the rain). Each is an OGG with its loop points in a
 * JSON beside it (as the sound-composer exports them): the intro plays
 * once, then the loop repeats. A change fades the old one out while the
 * new one fades in; asking again for what already plays changes nothing.
 */
import { audioOutput, loadBuffer } from './output.ts'

/** A layer that loops: music over the ambience. */
type Layer = 'music' | 'ambience'

/** The loop points, as `<id>.json` holds them. */
interface LoopPoints {
  loopStartSeconds: number
  loopEndSeconds: number
}

interface Playing {
  stop: (fade: number) => void
}

const FADE_SECONDS = 1
const AMBIENCE_GAIN = 0.6

const playing: Record<Layer, Playing | null> = { music: null, ambience: null }
// What each layer was last asked to play: a slow load must not start
// something the player already walked away from.
const wanted: Record<Layer, string | null> = { music: null, ambience: null }

async function loopPoints(url: string): Promise<LoopPoints | null> {
  try {
    const response = await fetch(url.replace(/\.ogg$/, '.json'))
    if (!response.ok) return null
    return (await response.json()) as LoopPoints
  } catch {
    return null
  }
}

/** Plays `url` (an OGG with its loop JSON) on `layer`, or silence for null. */
async function playLoop(layer: Layer, url: string | null): Promise<void> {
  if (wanted[layer] === url) return
  wanted[layer] = url
  playing[layer]?.stop(FADE_SECONDS)
  playing[layer] = null
  if (url === null) return
  const [buffer, points] = await Promise.all([loadBuffer(url), loopPoints(url)])
  const target = audioOutput()
  if (buffer === null || target === null || wanted[layer] !== url) return
  const { ctx, buses } = target
  const source = ctx.createBufferSource()
  source.buffer = buffer
  source.loop = true
  source.loopStart = points?.loopStartSeconds ?? 0
  source.loopEnd = points?.loopEndSeconds ?? buffer.duration
  const gain = ctx.createGain()
  const level = layer === 'ambience' ? AMBIENCE_GAIN : 1
  gain.gain.setValueAtTime(0.0001, ctx.currentTime)
  gain.gain.exponentialRampToValueAtTime(level, ctx.currentTime + FADE_SECONDS)
  source.connect(gain).connect(buses.music)
  source.start()
  playing[layer] = {
    stop: (fade) => {
      const now = ctx.currentTime
      gain.gain.cancelScheduledValues(now)
      gain.gain.setValueAtTime(Math.max(gain.gain.value, 0.0001), now)
      gain.gain.exponentialRampToValueAtTime(0.0001, now + fade)
      source.stop(now + fade)
    },
  }
}

/** Where a piece of music is served. */
function musicUrl(id: string): string {
  return `/music/${id}.ogg`
}

/** Plays the piece `id` (`public/music/<id>.ogg`), or stops the music for null. */
export function playMusic(id: string | null): void {
  void playLoop('music', id === null ? null : musicUrl(id))
}

/** Plays an ambience under the music (`public/sfx/<id>.ogg`), or stops it for null. */
export function playAmbience(id: string | null): void {
  void playLoop('ambience', id === null ? null : `/sfx/${id}.ogg`)
}
