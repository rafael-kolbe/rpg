# 0060 — Every shop asks the listed price; tools come from the Tool Store

- **Status:** accepted
- **Date:** 2026-12-06

## Context

Each shop set its own price for each good, so the same potion could cost
something different in two places. Tools came from chests and from the
Valcrest Market, which is being redesigned, as are the Technique and Magic
shops.

## Decision

- A shop only lists what it sells; every shop asks the good's **listed
  price** (an item's or a piece's `price`, a tool's `price` in `tools.json`).
  Any shop still buys back at a fifth of it; tools are never sold back.
- The **Tool Store** in Valcrest sells the rope, the lantern and the
  crowbar. No chest holds a tool any more (the chest's `tools` field is
  gone).
- The Market and the Technique and Magic shops are sealed until they are
  redesigned. While they are, no trainer is open to reset a Mastery Tree.

## Consequences

- The wiki shows one buying price, no range.
- The crowbar left the sewer's storage chest: its trails are shortcuts and
  optional places, so the story does not need it.
