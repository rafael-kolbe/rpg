import { useEffect } from 'react'

import { playAmbience, playMusic } from '../audio/music.ts'
import type { GameView } from '../protocol/generated/GameView.ts'

/**
 * What the game sounds like now: the music the server names (the battle's
 * own, else the place's) and the rain under it while the sky rains.
 * Leaving the game screen silences both.
 */
export function useGameAudio(game: GameView | null): void {
  const music = game?.music ?? null
  const raining = game !== null && game.sky !== 'clear'
  useEffect(() => playMusic(music), [music])
  useEffect(() => playAmbience(raining ? 'rain' : null), [raining])
  useEffect(
    () => () => {
      playMusic(null)
      playAmbience(null)
    },
    [],
  )
}
