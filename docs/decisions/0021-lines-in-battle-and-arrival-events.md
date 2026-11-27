# 0021 — Lines said in battle; several arrival events per node

- **Status:** accepted
- **Date:** 2026-11-26

## Context

- The Water Elemental shrugs off plain attacks. A warning before the fight
  was easy to miss. The author wants Rain to say it **in the battle**, the
  first time a plain attack lands: the blow shows "Immune", time stops, a box
  shows Rain's line, and Z or a click goes on.
- At night both town gates must send the player back in. A node held one
  arrival event, and conditions have no OR, so the west gate could not hold
  both "night" and "plains closed".

## Decision

**Engine**
- `CombatantSetup::lines` is a list of `FoeLine {when, speaker, message}`.
  - `LineTrigger::ShrugsOff` fires when a blow it is immune to lands.
  - Each line is said once per battle, and only while its speaker stands
    (the speaker is a combatant name id, `hero-rain`).
- A line said emits `LineSaid`. When the player commands the party, it also
  sets `Battle::line`, and `step` does nothing until
  `Battle::continue_after_line`. That input is recorded
  (`PlayerInput::ContinueAfterLine`), so a resumed battle replays it. When
  the engine plays both sides (sim, auto battle) it never waits.

**Protocol and client**
- `BattleState::line` and `ClientMessage::ContinueAfterLine`.
- The line box takes Z, Enter or a click. Meanwhile the command menu does not
  listen: two window listeners re-rendering in one key event would drop the
  screen's.
- A key pressed in the first 300 ms is ignored (it was meant for the menu),
  and each line is answered once.

**World**
- `NodeDef::events` is a list. Arriving plays the first event whose condition
  holds. The west gate lists the night first, then "Plains closed".

## Consequences

- Any monster can carry battle lines with data only. New triggers (HP
  thresholds, a status taken) are new `LineTrigger` variants.
- Ordered arrival events stand in for OR wherever a place reacts to several
  story states.
