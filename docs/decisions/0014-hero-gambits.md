# 0014 — Heroes fight on their own by gambits

- **Status:** accepted
- **Date:** 2026-11-22

## Context

Heroes the engine plays (auto-battle, guests, the simulator and the campaign
bot) used the monsters' AI: a class script of rules, most of them drawn at
random by weight. A script cannot tell a foe immune to fire from one weak to
it, heals whoever its rule names even at full HP, and two heroes could revive
the same ally. The bot lost fights a person found easy, so balance numbers
read too hard. The player is also meant, later, to set how their allies fight,
like the gambits of Final Fantasy XII.

## Decision

- An AI is either a **script** (monsters, unchanged: phases, rules, weights)
  or **gambits** (heroes): `"ai": {"script": {...}}` or
  `"ai": {"gambits": [...]}`.
- A gambit is *who* (foe, ally, self), *when* (a condition on that
  combatant) and *what* (attack, an action it knows, an item). The first
  gambit that finds a worthwhile target wins; none → the best attack.
- The engine judges every try with the battle's own numbers: expected
  damage with defense, hit chance, affinities and barriers; healing that is
  needed; statuses by their chance and never on the immune or the afflicted;
  help another ally is already giving is skipped. The best-worth target wins.
- Each class carries its default gambits (`classes.json`); a hero uses the
  ones whose actions it knows. Player-edited lists are the next step: the
  type is already the one a save would hold.

## Consequences

- Monster scripts keep their randomness and their boss phases; only the
  heroes got smarter.
- Simulated wins rose (Injured Lich at −65% attributes: 18% → 84%), so
  balance read from `make sim` is closer to a person playing.
- The campaign bot also keeps money for the inn, rests before grinding and
  skips places the story moved past, which the smarter fights exposed.

## Update (2026-11-22)

- Two conditions split a party's work: `toughest` (the standing member of its
  side with the most max HP) and `not_toughest` (its escort; holds for no one
  once the toughest stands alone). The warrior opens on the toughest foe, the
  archer on the escort, so against Grosk one hero holds the boss while the
  other clears the goblins he calls.
- A knockout keeps the blow's full worth plus a quarter of the foe's max HP.
  Capping a finishing blow at the HP left made a hero spread its hits over
  fresh foes instead of finishing a wounded one.
