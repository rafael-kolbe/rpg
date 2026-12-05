# 0053 — Saves are written off the battle tick

- **Status:** accepted
- **Date:** 2026-12-05

## Context

A connection's loop stepped the battle and then awaited the database
before sending the tick's update: every command, and once a second while a
game battle ran, the update waited for a transaction of two upserts. Here
that takes a few milliseconds, but a cloud database on another machine
answers in tens, and every player of the battle would feel it. The author
set the bar: a tick resolves within 50 ms on the server.

A measurement over every sandbox scenario (about 258,000 ticks with the
monsters' AI and the heroes' gambits, the state built and serialized as the
server sends it) gave 0.006 ms for the median tick and 0.19 ms for the
worst: the engine is far below the bar; the database was the only wait on
the path.

## Decision

- Each connection has a background writer (`saves::Saver`). The loop hands
  it the game as it is now (`saves::Stored`, a copy of the save and of the
  progress, about 2 KiB) and goes on at once.
- The writer keeps only the newest copy (a `tokio::sync::watch` channel):
  a store waiting is replaced by a newer one, never queued behind it.
- Before writing, the writer checks the game is still the account's live
  one (`open_games::Claim`), so a store waiting while a newer tab opened
  never overwrites it.
- A closing connection hands over its last copy and waits for the writer
  to finish, so a reload still resumes the battle where it was.

## Consequences

- A failed store is logged, as before; the battle never stops for it.
