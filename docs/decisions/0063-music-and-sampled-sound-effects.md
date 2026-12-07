# 0063 — Music per place and boss, sound effects sampled from a SoundFont

- **Status:** accepted
- **Date:** 2026-12-07

## Context

The game had no music, and its battle sounds were synthesized in the
browser from tones and noise: no files, but thin. The author composes the
game's music in the sound-composer, which renders with the GeneralUser GS
SoundFont and exports loopable OGG (the loop points in a JSON beside it).
The same SoundFont has real hits, bells, choirs, brass and GS sound effects
(rain, thunder, wind, bubbles, explosions).

## Decision

- **Music is content.** An instance names what plays there (`music`); a
  fixed battle or a story battle may name its own (`music`, the bosses').
  The server sends `GameView.music`: the battle's own while it is fought,
  else the place's; a battle without one keeps the place's playing. The
  files live in `web/public/music/<id>.ogg` + `<id>.json`; `content-check`
  fails on a named piece without them. `make music` re-exports them from
  the composer's songs.
- **Sound effects are samples.** `audio/effects.json` writes each effect in
  the composer's notation on SoundFont presets; `make sounds` renders them
  into `web/public/sfx/`. The client plays the files, each at its own
  loudness; the synthesizer is gone.
- **Rain is heard.** While the sky rains, a looped rain ambience (with a
  distant thunder) plays under the music.
- **Volumes in Config:** music and sound effects, 0–100% in steps of 25,
  kept in the browser (music 50%, effects 75% until changed). The battle's
  on/off sound button stays.
- The music's sources stay in the composer (the author's songs); the
  effects' source is versioned here, since only this game uses it.

## Consequences

- About 16 MB of audio in the repository and the image; each piece loads
  when first played, the effects when a battle opens.
- GeneralUser GS (S. Christian Collins) is credited in Config → Credits;
  its license allows music and sounds made with it in a game.
- A new piece: compose it, name it in the content, `make music`.
