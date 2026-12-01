# 0027 — The elemental table by defender level

- **Status:** accepted; Death's minor weakness changed by 0033
- **Date:** 2026-11-27
- **Supersedes:** the multiplier of 0023 (tiers, relations and tier 3 effects stay)

## Context

0023 multiplied three parts: the level (each point of weight 1/3/6/10 above
the target +25%, up to ×3.25), the relation (×2 beating, ×1.5 a pair) and the
tier (×1.5 / ×2 / ×2.5). Seen in the wiki chart, it ran away: Plasma 4 on
Earth 1 dealt 812%, Fire 4 on Wind 1 650%. A higher tier also outweighed a
direct counter: against the Injured Lich (Dark 3) Gravity, tier 3 with no
relation, beat Holy, its pair. Equipment and buffs still multiply on top, so
the author wanted the elemental part at 300% or less.

Two in-between fixes were weighed and set aside:
- Adding the parts instead of multiplying them capped the damage at 245%,
  but kept 16 level combinations per pair of elements.
- Lowering the levels to an intensity of the defender's element. In that
  model a lower tier was divided while a Neutral blow kept 100%, so the
  physical attack became the only sensible choice against tier 2 and 3
  bosses.

## Decision

Modeled on the pre-renewal Ragnarok table's shape (not its numbers):
- **Blows have no level.** An attack's element (`Option<Element>`, none for
  Neutral) always strikes at level 1. Only the defender's element has a level,
  1 to 4: how dense it is. A higher level always favors the defender: what
  beats it hurts less, lower tiers less still. This is the reverse of
  Ragnarok, where a higher level also deepens the weakness. There, a level 4
  tier 1 element was only worse off than a level 1 one, since nothing sits
  below tier 1 for it to resist.
- **One row per relation, one value per defender level**, never above 200%
  (`crates/engine/src/element.rs`). Relations move in steps of 25% and tiers
  in steps of 10%, so any relation outweighs any tier difference, and
  resistance never goes below 50%: 25% steps made a tier pull as hard as a
  relation and halved the physical attack in a single step.
  - beats 200/200/175/150;
  - pair 200/175/150/150;
  - minor weakness 150/150/125/125;
  - two tiers above 140/130/120/120;
  - one tier above 120/120/110/110;
  - even 100;
  - one tier below 90/80/70/60;
  - two tiers below 80/70/60/50;
  - beaten: immune;
  - the same element absorbs 25/50/75/100%.
- **Minor weaknesses**, so every tier 3 foe has a counter heroes can reach:
  Holy → Death, Shadow → Life, Ice → Plasma, Lightning → Gravity.
- **Neutral strikes as tier 1 with no relation**, so a higher tier resists the
  physical attack as much as it resists Fire. Ghost stays immune to Neutral.
- **A Neutral target** takes every elemental blow whole. A Neutral blow deals
  100/75/50/50% to it by its level: a dense Neutral foe (a golem) stands up to
  the physical attack and is open to magic. 25% at level 4 was set aside,
  because it would leave a physical fighter as dead weight.
- **A hero defends at level 1**, and element sources do not stack.
- **Tier 3 effects** (Life's drain, Gravity's and Death's units, Plasma's
  statuses) scale by the striker's own element level. Tier 3 belongs to rare
  monsters and bosses, and their own element is that one.
- Equipment and buff bonuses add up among themselves and multiply the table's
  value (unchanged).

## Consequences

- The highest elemental multiplier is 200%, against 812% before; the lowest damage is 50%. A counter always beats
  a higher tier, and magic of the right element beats the physical attack
  against high-tier foes.
- The wiki shows one chart per defender level (the level picker), and a
  monster's page a single row at its own level.
- Content writes an action's element as a plain name (`"element": "fire"`).
  `Elemental` and `ElementLevel::weight` are gone.
