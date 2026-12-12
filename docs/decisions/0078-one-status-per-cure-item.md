# 0078: A cure item cures one status

Date: 2026-12-11

## Context

Three items cured several statuses at once:

- **Waking Salts:** Sleep, Paralyze and Stun.
- **Honey Lozenge:** Silence and Exhaust.
- **Cleansing Draught:** ten statuses, Disease among them.

The author wants each item to cure one status. Items that cure several will
come later, as very rare drops.

## Decision

Each existing item now cures one status, and two new items cover what the
split left without a cure.

| Item | Cures | Note |
| --- | --- | --- |
| Waking Salts | Sleep | Same drops as before |
| Nerve Tonic | Paralyze | New: dropped by the monsters that drop Waking Salts, at the same chance |
| Honey Lozenge | Silence | Same drops as before |
| Bracing Tea | Exhaust | New: dropped by the monsters that drop Honey Lozenge, at the same chance |
| Cleansing Draught | Disease | Same id, so items in saves are kept. Common now, price 60 (was rare, 220) |

- `content-check` refuses an item whose action, with its second effect
  included, cures more than one status.

## Consequences

- No item cures Stun, Slow, Burn or Bleeding until the rare multi-cure items
  come.
