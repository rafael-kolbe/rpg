# 0065 — Percent passives weigh more: 16% at level 1, +8% or +12% a level

- **Status:** accepted
- **Date:** 2026-12-09

## Context

The Mastery Tree's percent passives grew by 2% or 4% a level (a weapon
mastery 2/4/6/8/10%, Discipline 4/8/12/16/20%), and Quick Reload's +effect
by 4%. Playing chapter 1, a point spent on them did not show in battle: the
author wants every point to be felt.

## Decision

- A passive that grew by **2%** a level now grows by **8%**; one that grew
  by **4%** grows by **12%**. Level 1 gives at least **16%**:
  16/24/32/40/48% and 16/28/40/52/64%. Counterattack (8–16%) and Shield
  Block (10–18%), which grew by 2% from a higher start, follow the first.
- **Quick Reload**, the one technic whose +effect was 4%: 16% at level 1,
  +12% at level 2's +effect and +24% at level 4's ++effect (up to 52%).
- The passives that grow by 3% (element boost and ward, Resolve, Patient
  Hunter) and the other technics' +effect steps stay as they were.

## Consequences

- The campaign bot (8 seeds) finishes the arc with 30 defeats instead of
  52, and less time in battle.
- The engine's caps still hold: damage taken is never cut by more than
  90%, Defense never passes its maximum.
