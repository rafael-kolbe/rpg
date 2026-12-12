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
    raised Skeletons fall. The party sees it coming (an intent aimed at
    everyone), so the player can swap the heroes' commands for potions
    that land right after it.
    - It deals True Damage of 80% of each hero's current HP.
    - It also brings Slow, Silence and Exhaust for 30 s. Each status has its
      own roll, resisted by Luck (`apply_random_statuses`, all three drawn).
    - It leaves the Lich winded: its next gauge fill is 75% slower
      (`Shape::slow_after`), the heroes' chance to recover.
- **Guests choose again after every action** that resolves (their intent is
  dropped and decided anew on the next tick). A guest who chose to attack
  just before the Breath now heals instead, while it still has a potion.
  The sim bot's own heroes keep their choice until their turn, so the
  baselines of every other scenario stay comparable. Monsters keep the
  intent they announced.
- **Summons fall with their caller.**
  - `Combatant::summoner` (who called or raised it) replaces the old
    boolean.
  - When a combatant is knocked out, everything it called that still stands
    falls too. This holds for every monster. Foes that began the fight stay.
- **Single forms.** `Summon { single }` lists forms of which only one of
  the caller's may stand at a time. While one does, the draw skips that
  form.
- **Grosk.**
  - Call Reinforcements still comes every 3 actions. Every 4 was tried
    (96% party wins against 86–90%) and dropped.
  - It may now also call a Goblin Shaman, one at a time.
  - Two new passives:
    - `Frenzy { percent: 15 }`: each ally that falls adds a Frenzy stack,
      +15% physical damage each, up to 10. The stacks never end.
    - `Forlorn { percent: 50 }`: −50% ATB while no ally stands.
  - In 300 simulated fights, 15% and 10% gave the same result. Grosk
    seldom gets past 2–3 stacks, so 15% stays.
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
| Injured Lich | 85% | ~35% (~65% if the heroes also react like a player) |
| Silver Harpy | 100% | 81% |
| Grosk | 94% | ~86–90% |
| Water Elemental | 25% | 32% |

- **Injured Lich.** Cursed Breath, not the higher M.Atk, makes the fight
  hard. Thirty seconds of Silence and Exhaust leave the party able to heal
  only with items. The scenario went from 8% (Breath alone) to ~35% with
  the winded gauge and guests that react. A bot whose heroes also react
  wins ~65%; that is closer to a player who answers the Breath.
- **Campaign bot.** All 8 seeds still finish. It now loses 14 fights (was
  31), one in the Lich's hall: guests who react help in every fight they
  join.
- **Bleeding.** Every Bleeding source changed: the Ranger's bolts and the
  monsters' bleeding blows now deal damage by the striker's body, not the
  target's max HP.
