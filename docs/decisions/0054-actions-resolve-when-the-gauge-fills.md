# 0054 — Actions resolve when the gauge fills

- **Status:** accepted
- **Date:** 2026-12-05

## Context

Only one action ran at a time: the battle's queue stayed busy for the
action's `durationTicks` (0.6 to 2.4 s), and a combatant whose gauge filled
meanwhile waited with it full. The author felt it as lag, at random (it
depended on someone having just acted), and in a multiplayer battle every
player would wait for the others. The game has no animations that take
time, so the wait bought nothing; the server resolves a tick in under a
millisecond.

## Decision

- An action resolves on the tick its gauge fills; gauges that fill on the
  same tick act in the order they filled. The queue stays only for that
  order and for someone out of time (Timeless), whose action waits.
- `durationTicks` leaves the actions (content, engine, wiki): it had no
  other use. A status keeps its own `durationTicks`.
- Wait still stops the battle's clock (gauges, status timers and pulses)
  while a hero has no command; only an escape's seconds run.

## Consequences

- A long action no longer holds the foes back. The campaign bot's eight
  seeds stay in the same band: 10.9 defeats and 90 minutes of battle on
  average, against 11.6 and 94 before.
