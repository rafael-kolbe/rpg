# 0076: Monster openers, bosses that cannot be locked, a stronger Den

Date: 2026-12-11

## Context

After 0075 gave every monster moves of its own, a playtest still felt the same
in every common fight. The battle logs said why: a common acts about twice
before it falls, so moves on a 3–5 action cycle rarely came out. Separately:

- a Boss that was Stunned or Silenced was as good as beaten, so the party's
  stuns decided the story fights;
- Well Rested (Barrier, Magic Barrier and Haste at once) and the Paladin's
  Protective Aura (16% to 48%) were too strong;
- the Dark Den, a secret and optional map, held level 2–11 monsters;
- some status descriptions spelled out damage formulas.

## Decision

- **Openers.** A new AI condition, `opening { percent }`: the rule holds on the
  combatant's first action, on a chance drawn once as it enters the battle.
  Every common opens with its signature move in 50% of battles; content check
  refuses 0% and 100%, so a fight never plays out the same way twice.
  Commons' cycles go from 3–5 to 2–3 actions.
- **Bosses never take Stun, Silence or Exhaust** (`MonsterRank::status_immunities`,
  merged into the combatant's immunities; not even Disease lets them through).
  The four story bosses' damage was lowered to keep their win rates
  (Injured Lich ~85%, Water Elemental ~25%).
- **Well Rested** is now only +50% ATB speed (a Haste still wins over it).
- **Protective Aura:** 8% at level 1, +3% each level, 20% at level 5.
- **Monster damage +10%** across the board; Elites and Minibosses were then
  set back to their targets (Elites ~90% party wins, Minibosses ~70–75%).
- **The Dark Den** holds Cave Bats (15), Hobgoblins (18) and Cave Trolls (23),
  and its Elite, the Gloomwing Matriarch, is level 25. The band-1 gear they
  dropped moved to the forest's and the first sewer level's commons. The Den
  has its own music, *Dark Den*.
- Status descriptions say what a status does, never its formula.

## Consequences

- The bot loses more often (31 defeats in 8 runs, against 14), mostly on the
  Plains, but every run finishes chapter 1.
- The Bronze bat-ear collecting missions now need the Den's level 15 bats, or
  the Galleries' bats.
- The Den's Elite still drops band-1 Rare pieces (no band-15 pieces of its
  theme exist yet).
