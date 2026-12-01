# 0032 — Skills in any order, with no trainer's lesson

- **Status:** accepted
- **Date:** 2026-11-28
- **Changes:** 0028 (a trainer sold level 1 of each skill)

## Context

0028 had the class trainer sell level 1 of each skill once, for kalds. The
town and the price held the strongest skills back for later in the story.
The author dropped that: a player should be free to raise skills in any
order, and even to rush a very strong one early.

## Decision

- **No lesson:**
  - A skill goes up with Mastery points alone, within its prerequisites.
  - The `price` of skills is gone.
  - The taught-skills set is gone.
  - The `LearnSkill` command is gone.
- **Trainers stay:**
  - The Valcrest shops still train their classes.
  - What a trainer does now is reset a hero's tree (500 kalds).
  - It resets only heroes of its classes, never a guest.
- **Abuse:** when a skill proves too strong early, there are two fixes:
  - raise its MP cost;
  - require a Mastery level besides its skill prerequisites.

  The second is a new rule, added when a skill first needs it.

## Consequences

- Money no longer drains into skills. The bot spends its points without
  visiting a trainer.
- Prerequisites, MP cost and point cost are now the only pacing of a
  tree. The wiki's tree and the learn-all budget still hold.
