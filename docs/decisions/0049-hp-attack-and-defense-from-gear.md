# 0049 — HP from level and toughness; Attack and Defense lean on gear

- **Status:** accepted; the interim weapon numbers and the monsters' old
  bases revised by 0050
- **Date:** 2026-12-05
- **Revises:** 0042 (hero Attack), 0044 (what Defense is made of)

## Context

Replaying chapter 1 after 0042–0044, the author found heroes dealing a lot
for their level, and their HP far too low: bosses with stronger skills
one-shot a party member (the Water Elemental of scene 17 killed Rain in one
spell). A hero's HP grew as `x^1.5` of the way to level 99, so at level 16 it
was 7% of its level-99 value while damage was already near 30% of its own.
The author also wanted damage to come less from the level and more from
gear and attributes, and armor to matter (Defense was Vitality + a few points
of armor).

## Decision

- **HP and MP** per class: `base + level × Level^1.385 + attribute × weight ×
  multiplier`, with Vitality (weight 20) for HP and Spirit (weight 2) for MP.
  The numbers have decimals in `classes.json` (`Pool`, kept as hundredths).
  Multipliers were set as if every class had 255 in the attribute (online, a
  Mage may raise Vitality like a Paladin): Mage 1.00 up to Paladin 1.70,
  Paladin under 20 000, Mage over 10 000. With the story's growth the front
  line has ~2.3× a Mage's HP from level 16 on (ranged heroes are attacked
  less). Mage MP stays close to before through mid-game, so spell costs hold.
- **Attack** (`engine::Stats`): about 10% level, 35–40% attributes, 50–55%
  weapon for a common weapon halfway through its level band:
  - neutral blow and technics: `2.3·main + 0.86·second + 1.95·Level +
    2.6·Atk`;
  - elemental basic attack (enchanted weapon, ammunition, chakra, Sacred
    Weapon): Magic replaces the second attribute and the weapon's M.Atk its
    Atk, so physical classes keep hitting with their own strength and Magic
    still pays off in the element;
  - spells: `1.08·Magic + 0.5·Spirit + 1.2·Level + 1.35·M.Atk`, ~0.56 of a
    blow with a weapon of the same band, as in 0042 option B.
- **Every weapon has Atk and M.Atk** (`content-check` refuses one without
  either), opening hybrid builds.
- **Defense** = `Vitality / 2 + armor × 2` (Magic Defense with Spirit), still
  softened by `Defense / (Defense + 100)`.
- Until the new equipment list (bands 1, 15, 40, 75, 99, with shop, common,
  semi-rare and rare pieces) is approved, today's weapons were moved to the
  new scale: Atk × 2.3 (the weapon adds what it added before), M.Atk 20% of
  the Atk (a mace 50%), a staff's M.Atk × 3.7 with an Atk of 40% of it.

## Consequences

- HP is 5–10× higher in chapter 1: monsters, still on the reduced old bases,
  are recalibrated next from the heroes' numbers (the campaign bot finishes
  every run without a defeat now).
- The test fixtures' armor was halved to keep their Defense where it was.
- `max_from_toughness` is gone; the HP and MP of a hero come only from
  `progression::max_of`.
