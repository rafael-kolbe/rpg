# 0069 — Monsters give twice the experience

- **Status:** accepted
- **Date:** 2026-12-10

## Context

After the defense and damage rework (0066, 0067) the story bosses need a
party at about the level the campaign expects, and reaching it took a lot of
grinding: the campaign bot fought ~175 battles (~90 min of battle) to finish
the first arc.

## Decision

Every monster's `xp` is doubled. Mastery EXP is the same amount as base EXP,
so it doubles too. Kalds, drops and the level and Mastery curves are
unchanged.

## Consequences

- Campaign bot, 8 seeds: ~105 battles (was ~175), 31 defeats (was 43),
  ~57 min of battle (was ~90), the arc ends at levels 17–19 (was 16–17).
- Story bosses are tuned at fixed levels in their `sandbox/ch1-*` scenarios,
  so their own balance does not change; the party just reaches them sooner.
