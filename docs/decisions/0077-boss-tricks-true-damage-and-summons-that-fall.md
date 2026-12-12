# 0077: Boss tricks, True Damage, and summons that fall with their caller

Date: 2026-12-11

## Context

After 0076 made bosses immune to Stun, Silence and Exhaust, the four story
bosses still fought the way they had before. Each one needed a trick of its
own:

- the Injured Lich lost its edge once its skeletons fell;
- Grosk kept calling goblins at the same pace however the fight went;
- the Water Elemental did nothing different after the party chose to stay;
- the Silver Harpy flew out of reach for too long and never punished melee.

Separately, a monster's summons outlived it. A fight could go on against
goblins whose chief was already dead.

## Decision

- **True Damage** (`Effect::TrueDamage { percent }`) is a kind of damage of
  its own, outside the elemental table: neither Neutral nor elemental. It
  takes a share of the target's current HP. No element, defense, barrier,
  cut, immunity or roll changes it, and it never misses.
- **Injured Lich.**
  - Its M.Atk goes from 85 to 125.
  - New spell, **Cursed Breath**. It comes once per battle, after both
    raised Skeletons fall.
    - It deals True Damage of 80% of each hero's current HP.
    - It also brings Slow, Silence and Exhaust for 30 s. Each status has its
      own roll, resisted by Luck (`apply_random_statuses`, all three drawn).
- **Summons fall with their caller.**
  - `Combatant::summoner` (who called or raised it) replaces the old
    boolean.
  - When a combatant is knocked out, everything it called that still stands
    falls too. This holds for every monster. Foes that began the fight stay.
- **Single forms.** `Summon { single }` lists forms of which only one of
  the caller's may stand at a time. While one does, the draw skips that
  form.
- **Grosk.**
  - Call Reinforcements now comes every 4 actions (was 3).
  - It may now also call a Goblin Shaman, one at a time.
  - Two new passives:
    - `Frenzy { percent: 15 }`: each ally that falls adds a Frenzy stack,
      +15% physical damage each, up to 10. The stacks never end.
    - `Forlorn { percent: 50 }`: −50% ATB while no ally stands.
  - In 300 simulated fights, 15% and 10% gave the same result (96% party
    wins). Grosk seldom gets past 2–3 stacks, so 15% stays.
- **Water Elemental (story).**
  - New AI condition `escape_turned_down`: an escape was offered and the
    party stayed.
  - The Keep fighting button now sends `stay` to the server, which closes
    the offer at once (`Battle::stay`, recorded for replay). The offer
    running out also counts.
  - Its next action is then **Elemental Barrier**, once per battle.
    - The barrier has 10 charges. Each stops one elemental blow aimed at
      anyone of its side: the blow deals 0, brings nothing, and does not
      heal a body of its element.
    - A 5-hit elemental skill spends 5 charges, and so does an elemental
      basic attack.
    - Neutral blows and True Damage pass.
- **Silver Harpy.**
  - Flight lasts 20 s (was 45 s).
  - New passive Counterattack 48%, the Warrior's at level 5.
  - New passive `SpellStatus`: its Wind spells that hurt a foe bring
    Bleeding at 60% accuracy for 15 s.
  - It also learns Wind Blade (a single-target Wind spell, weight 1 beside
    Thunderous Feather). Before this, Cutting Gale (once, at 20% HP) was its
    only Wind spell, and Bleeding would almost never have come out.
- **Bleeding.**
  - It used 10% of max HP every 3 s, at most 50.
  - It now pulses every 2 s, using Poison's formula with the body in place
    of Magic: `5 + Level / 2 + 3 × (Strength + Dexterity) / 2` of whoever
    cut.
  - Healing received is still halved.
- **The wiki** lists a monster's passives on its page. Status badges also
  show Break, Frenzy and Elemental Barrier counts in the corner.

## Consequences

Simulated results, 200 runs each (party wins):

| Fight | Before | After |
| --- | --- | --- |
| Injured Lich | 85% | ~8% (42% with the higher M.Atk alone) |
| Silver Harpy | 100% | 81% |
| Grosk | 94% | 96% |
| Water Elemental | 25% | 32% |

- **Injured Lich.** Cursed Breath, not the higher M.Atk, makes the fight this
  hard. Thirty seconds of Silence and Exhaust leave the bot party unable to
  heal. Using the Breath every 4–5 actions dropped the scenario to 1%.
- **Campaign bot.** All 8 seeds still finish. It now loses 41 fights (was
  31), 7 of them in the Lich's hall, where it trains and tries again.
- **Bleeding.** Every Bleeding source changed: the Ranger's bolts and the
  monsters' bleeding blows now deal damage by the striker's body, not the
  target's max HP.
