# 0015 — Foes are known only once analyzed; numbers show on the target

- **Status:** accepted
- **Date:** 2026-11-22

## Context

Damage barely varied (93.8%–100% of the formula), descriptions had no
numbers, and the hero gambits read every foe's weaknesses and immunities for
free. The player wants to see what a command would do before using it, without
being handed the foe's secrets.

## Decision

- **Variance** is ±15% of the formula, so the spread grows with the damage.
  Healing does not vary.
- **Analyzed** is a status: a foe's attributes, weaknesses, resistances and
  immunities become known to the other side for the rest of the battle. It survives a
  knockout and a revival (the only status that does) and goes away when the
  creature turns into another one. **Identify** (technic, one foe, 0 MP;
  every class learns it at level 1) and **Supernatural Sense** (magic, every
  foe, 10 MP per target, `mpPerTarget`) give it.
- **Preview**: while the player aims, the client asks the server what the
  command would do (`preview` message) and shows it over the target: the
  damage range with the hit chance, healing, MP, revival HP or a status
  chance. Over an ally it always shows; over a foe only once it is analyzed,
  since every number depends on its attributes. Only for heroes the player
  commands.
- The gambits weigh actions with the same estimate, so they know exactly what
  the player knows: of a foe not analyzed, its HP and statuses, judging as if
  it had no defense, evasion or affinity.
- The Description window shows the fixed numbers only (`numbers` in the
  catalog: amount, percent, seconds).

## Consequences

- Average damage rose about 3% (the old roll averaged 97%).
- The gambits no longer avoid an immunity they have not analyzed; the
  Archer's default list identifies the enemy leader first.
- A preview is a round trip to the server; it only runs while aiming.
