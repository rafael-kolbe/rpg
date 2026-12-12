# CLAUDE.md

Browser RPG with ATB battles (Final Fantasy 7 style). Story Mode (single-player)
and Online Mode (co-op); every rule runs on the server.

- **Game design (current, in Portuguese):** `PLAN.md`. Read the relevant section
  before implementing a feature; it is the source of truth for rules.
- **Why things are the way they are:** `docs/decisions/` (one ADR per decision).
- **The story (canon, open questions, ideas, in Portuguese):** `STORY.md`.
- **This file:** where things live and how to work here. Keep it current.

## Where things live

One place per concept. Before creating a file, type or function, search for an
existing one. When a concept is added or moved, update this table in the same
change.

| Concept | Location |
| --- | --- |
| Battle loop: ticks, commands given while charging, withdrawing, actions resolving as gauges fill, an escape offered and turned down (`stay`), a guest choosing again after each action, a great blow leaving its user winded, lines said in battle (time stops until read), knockouts (summons fall with their caller, a Frenzy's stacks), end of battle | `crates/engine/src/battle.rs` |
| Applying action effects (a blow's numbers before its rolls, then the rolls; True Damage; an Elemental Barrier stopping a blow; healing, statuses, a spell's status passive; summons, one of a single form at a time), what carries them (reach, secondary attribute), a spell's echo | `crates/engine/src/effects.rs` |
| Damage and healing formulas (pure math: the Defense curve, the hit chance, the perfect dodge; the monsters' reduced Attack) | `crates/engine/src/damage.rs` |
| The elemental table: elements, tiers, relations and minor weaknesses, the defender's level, what a blow does (pure math) | `crates/engine/src/element.rs` |
| ATB gauge speed | `crates/engine/src/atb.rs` |
| Status kinds and timers, passives (Guard, Counterattack, the Mastery Tree's and the gear's: damage against a race, a size or a boss, wards, a spell set off on a hit, drain, thorns, thrift, channel, triumph, frailty, misfortune, full revival; a monster's frenzy, forlorn and spell status) | `crates/engine/src/status.rs` |
| Placing and ending statuses (potency, Break stacks, a sturdy boss's firmness, Disease, a Sacred Veil's and an Impetus's charges), pulses (Poison, Bleeding, Burn, Regen, Serenity) and MP drains | `crates/engine/src/conditions.rs` |
| Body size and weapon kinds (the size × weapon table) | `crates/engine/src/size.rs` |
| Races (every monster has one; heroes are Humanoid) | `crates/engine/src/race.rs` |
| Monster AI scripts, the AI choice (script or gambits) and intents (announced targets) | `crates/engine/src/ai.rs` |
| Hero gambits (auto-battle, guests): conditions, judging what an action is worth | `crates/engine/src/gambit.rs` |
| What an action would do as its user sees it (target preview, what identifying reveals) | `crates/engine/src/preview.rs` |
| Attributes and derived stats (Attack and Magic Attack, Defense points by the class's weights, Precision, Evasion, perfect dodge) | `crates/engine/src/stats.rs` |
| Action, effect, element, item definitions, menu order type | `crates/engine/src/action.rs` |
| Battle setup and its validation, monster categories (`MonsterRank`) | `crates/engine/src/setup.rs` |
| Battle events | `crates/engine/src/event.rs` |
| Deterministic RNG | `crates/engine/src/rng.rs` |
| Battle record and replay (resume a battle where it was) | `crates/engine/src/record.rs` |
| Engine unit-test fixtures | `crates/engine/src/test_support.rs` |
| Loading content | `crates/content/src/lib.rs` |
| Sandbox scenarios: written battles and campaign battles by id (with Mastery builds, gear, gambits and strengthened monsters) | `crates/content/src/scenario.rs` |
| Content validation (`content-check`) | `crates/content/src/validation.rs` |
| Battle simulator CLI | `crates/sim/src/main.rs` |
| Campaign bot (plays chapter 1, trains before bosses, raises its class build; balancing and the arc test) | `crates/sim/src/campaign.rs` |
| The bot's gambit sets by fight (Common, Boss, Survival; `sim --gambits`) | `crates/sim/src/gambit_sets.rs` |
| Campaign content types (regions, instances, nodes, trails, heroes (the skills a guest brings, gambits of their own), monsters, dialogues, shops, equipment and its slots and kinds, what a piece or set gives (`GearBonus`, its bounties, `SetDef`), a class's gear, loot, tools, quest items, missions and what each rank pays, sealed boxes, Guild ranks, story effects) | `crates/world/src/def.rs` |
| A game in progress: commands, scenes, story effects, battles ordered (and escaped), rewards and drops (items, gear, loot, quest drops), equipping, buying and selling (every shop at the listed price), the inn (Well Rested), missions (kill, gather, collect; the Guild's board: drawn missions, proofs of the hunt, handing in), sealed boxes, the party's conversations on arrival and looking around (thoughts), the sky, auto saves and Game Over, a map's Elite and its rare foes (met while the server says they are up) | `crates/world/src/game.rs` |
| Levels, experience, hero stats and gear | `crates/world/src/progression.rs` |
| Mastery Trees: skills, the five-level pattern, prerequisites, point costs and budget rules, a hero's Mastery (level, EXP, raises), a skill's own action from its chosen options | `crates/world/src/mastery.rs`; data in `content/world/trees.json`, texts in `locales/<locale>/skills.ftl`; what a hero fights with (own skills, passives) in `crates/world/src/lib.rs` |
| What is saved: shared progress, per-mode save (the Guild's board, proofs, boxes), modes, checkpoints, content epoch | `crates/world/src/save.rs` |
| What the player sees of a game (fog of war, party, scene) | `crates/world/src/view.rs` |
| World content checks and needed messages | `crates/world/src/validate.rs` |
| World unit-test fixture | `crates/world/src/test_world.rs` |
| Actions and items (data); where they sit in the battle menus | `content/actions.json`, `content/items.json`; `content/menus.json` |
| Campaign world (data; `start.json` holds the content epoch, `tools.json` the tools that open secret trails and their prices, `quest-items.json` what the story and the collecting missions ask the party to carry, `loot.json` what is only worth selling, `sets.json` the gear sets, `rewards.json` what a mission of each rank pays, `boxes.json` the sealed boxes) | `content/world/*.json`, `content/world/instances/<id>.json` |
| Sandbox scenarios (data) | `sandbox/*.json` |
| Sandbox-only engine tools (KO, apply status, fill gauge) | `crates/engine/src/debug.rs` |
| Generic Rust helpers (numbers, text…) | `crates/utils/src/` |
| Wire protocol: WebSocket messages | `crates/protocol/src/messages.rs` |
| Wire protocol: battle state as the client sees it | `crates/protocol/src/state.rs` |
| Wire protocol: `/api/health` | `crates/protocol/src/health.rs` |
| Wire protocol: accounts and session (`/api/accounts`, `/api/session`) | `crates/protocol/src/account.rs` |
| Account routes, session cookie | `crates/server/src/accounts/mod.rs` |
| Username/password rules, password hashing, recovery keys, session tokens | `crates/server/src/accounts/credentials.rs` |
| Account and session queries | `crates/server/src/accounts/store.rs` |
| Game saves (progress, per-mode save) and each connection's background writer (`Saver`) | `crates/server/src/saves.rs` |
| Rare foes' respawn (Minibosses, respawning Bosses): when each fallen one comes back, global, kept in `rare_spawns` | `crates/server/src/rare_spawns.rs` |
| Wire protocol: `GET /api/game` | `crates/protocol/src/game.rs` |
| Failed login/recovery rate limit | `crates/server/src/accounts/rate_limit.rs` |
| One live game per account (a newer tab closes the older) | `crates/server/src/open_games.rs` |
| Database schema (SQLx migrations, applied at server startup) | `migrations/` |
| Checked query metadata for offline builds (generated, committed) | `.sqlx/` |
| Game and battle session per WebSocket connection (`/ws`), handshake origin check, message limits | `crates/server/src/ws.rs` |
| Sandbox scenarios loaded by the server, the setup screen's lists and custom battles | `crates/server/src/sandbox.rs` |
| Generated TS types of the protocol (never edit) | `web/src/protocol/generated/` |
| Server entry point, CLI commands | `crates/server/src/main.rs` |
| Server configuration (env vars) | `crates/server/src/config.rs` |
| HTTP routes (`/api/*`, static client) | `crates/server/src/http.rs` |
| Docker healthcheck command | `crates/server/src/healthcheck.rs` |
| UI text and game text, per language (story lines in `story.ftl`, place descriptions and Tauryen's thoughts in `places.ftl`, party banter in `banter.ftl`) | `locales/<locale>/*.ftl` |
| i18n runtime in the client | `web/src/i18n/` |
| API calls from the client | `web/src/api/` |
| Sign-up, login and recovery pages, recovery key notice, account status | `web/src/account/` |
| Mode choice, game screen, instance map and the Move list (keyboard walking to any neighbor), dialogue, shop, trainer, world map and mission board windows, mission tracker | `web/src/game/` |
| The game menu (party, commands) and its screens: items, skills (the Mastery Tree as icons, each skill's own in `skill-icons.ts`), equip, status, config (and its credits); the hero carousel; a piece's effects and set (`GearEffects`, `passive-text.ts`) | `web/src/game/menu/` |
| Generic TypeScript helpers (classNames, percentOf, fetchJson…) | `web/src/utils/` |
| Shared UI components (Window, MenuList as a list or a grid, Gauge, Button, Select, StatLines: a thing's numbers in green, SkyOverlay: a rainy sky over the map and the battle…), menu keyboard keys (`useMenuKeys`) and grid cursor moves | `web/src/ui/` |
| App-level components (language picker) | `web/src/components/` |
| Portraits: one SVG per name message id (`hero-…`, `npc-…`, `monster-…`, `sandbox-…`), the `Portrait` disc that shows it (or the initials) | `web/src/avatars/` (drawings in `art/`) |
| Battle screen, command panel (Action and Description windows, packed spell grids), HP/MP/ATB bars under the avatars, a foe's rank frame around its portrait (`RankFrame`), intents, chosen commands and target lines, the preview over the aimed target, the withdraw (C) flow, the line box, which sound each event plays, WebSocket hook | `web/src/battle/` |
| Audio in the client: the output and its buses (music, effects), the volumes, the battle sounds, the looping music and the rain ambience | `web/src/audio/`; what plays in the game: `web/src/game/use-game-audio.ts` |
| Audio files: music (`<id>.ogg` + loop `<id>.json`, named by content `music`), sound effects | `web/public/music/`, `web/public/sfx/` (rendered from `audio/effects.json` by `make sounds`; music by `make music`, from the sound-composer) |
| Sandbox page, battle setup screen and debug panel | `web/src/sandbox/` |
| Game wiki: the player's (`/wiki`, what the account knows, `GET /api/wiki`) and the whole one (`/sandbox/wiki`, sandbox builds, `GET /api/sandbox/wiki`); a database website of its own look: search, sortable lists, a page per monster, item, equipment, action, class (its Mastery Tree drawn) and place (each node and what is there), the elemental chart, statuses and the damage calculator (a Mastery build, the blow step by step, what the monster does back, against every monster; `POST /api/wiki/damage`) | `web/src/wiki/`; data from `crates/protocol/src/wiki.rs` (places: `wiki_instances.rs`; the calculator: `damage.rs`, by `engine::explain_against` in `crates/engine/src/explain.rs`); what the account knows: `world::Known` in `crates/world/src/save.rs`, noted in `crates/world/src/game.rs` |
| Pages and routing | `web/src/pages/`, `web/src/App.tsx` |
| Browser tests (Playwright) | `web/e2e/` |
| Quality scripts used by `make check` | `scripts/`, `web/scripts/` |
| Database backup job | `scripts/backup.sh` (run by the `backup` service) |

Dependency direction (enforced by Cargo): `world` → `engine`; `protocol`,
`content` → `engine`, `world`; `server` and `sim` → all; `engine` and `world`
never depend on I/O, network, clock or OS randomness; `utils` depends on
nothing and anyone may use it.

## Commands

| Command | What |
| --- | --- |
| `make check` | Everything that must pass before a task is done (starts the dev database: queries are checked against it, and the server's tests write accounts and saves of their own there) |
| `make fmt` | Format Rust and web code |
| `make dev-db` / `make dev-server` / `make dev-web` | Local development with hot reload (db on 5433, server on 3000, Vite on 5173) |
| `make up` / `make up-d` / `make down` | Production-like stack on http://127.0.0.1:8083 (`PORTA_LOCAL` in `.env`, the my-server convention) |
| `make protocol-types` | Regenerate TS types after changing `crates/protocol` |
| `make sqlx-prepare` | Refresh `.sqlx/` after adding or changing a query (needs the dev database, started for you) |
| `make docs` | Build and open rustdoc for the whole workspace |
| `make sim` / `make sim RUNS=1000` | AI-vs-AI battle log / balancing summary (`SEED`, `SCENARIO`, `LEVEL` for campaign scenarios) |
| `make sim-campaign` / `RUNS=8` | A bot plays the campaign's first arc: full log / levels, defeats and battle time per seed |
| `make e2e` | Build the client and run the Playwright browser tests (starts its own sandbox server) |
| `make sounds` / `make music` | Render `audio/effects.json` into `web/public/sfx` / export the music the content names into `web/public/music`, with the sound-composer (`COMPOSER=../../sound-composer`) |
| `make stale-comments` / `BASE=origin/main` | Comments whose code changed since `BASE` (default `HEAD`) while they did not: to review |
| `make coverage` | Line coverage of the unit tests: Rust (`target/llvm-cov/html`, needs `cargo-llvm-cov`) and the client's `.ts` logic (`web/coverage`); browser tests are not counted |
| Sandbox in the browser | `make dev-server` + `make dev-web`, open `/sandbox` (setup screen) or `/sandbox/battle-basic` (`?seed=42&auto=1&speed=400&time=active`) |
| Play the campaign | `make dev-db` + `make dev-server` + `make dev-web`, open `/signup` (or `/play` when logged in) |

Builds use `SQLX_OFFLINE=true` (set by the Makefile, Playwright and the
Dockerfile): queries are checked against `.sqlx/`, never a live database. A
new or changed migration or query needs `make sqlx-prepare`.

`cargo` lives in `~/.cargo/bin`; the Makefile adds it to `PATH`. In a bare
shell, `source ~/.cargo/env` first.

## Conventions

Everything in the repository is in **English**: code, identifiers, content ids,
comments, commit messages, docs. Exceptions: `PLAN.md` and `STORY.md` (design
conversation, in Portuguese).

| Where | Convention | Example |
| --- | --- | --- |
| Rust types, traits, enum variants | `UpperCamelCase` | `Combatant`, `Status::Distracted` |
| Rust functions, variables, modules, files | `snake_case` | `apply_damage`, `atb_gauge.rs` |
| Rust constants | `SCREAMING_SNAKE_CASE` | `TICK_MS` |
| TS variables, functions | `camelCase` | `selectTarget` |
| React components and TS types | `PascalCase`, component file `PascalCase.tsx` | `BattleScreen.tsx` |
| Other TS files | `kebab-case` | `fetch-health.ts` |
| Content ids | `kebab-case`, unique per kind | `iron-sword`, `forest-wolf` |
| Fluent message ids | `<kind>-<id>` (+ `.attribute`) | `item-iron-sword`, `ui-server-status` |
| Postgres tables / columns | `snake_case`, tables plural | `recruits`, `created_at` |
| Protocol fields / enum values | `camelCase` / `snake_case` on the wire | `{"status": "ok"}` |
| Commits | Conventional Commits | `feat(engine): add distracted status` |

### Rust

- Idiomatic Rust, not simplified Rust: newtypes for ids, enums with data instead
  of boolean/`Option` combinations, errors as values (`thiserror` in libraries,
  `anyhow` in binaries). No `unwrap()`/`expect()` outside tests.
- **No speculative abstraction.** A trait, generic or layer needs a second real
  use. One use = concrete code.
- **`unsafe` is denied workspace-wide.** If truly unavoidable: `#[allow(unsafe_code)]`
  on the smallest block, a `// SAFETY:` comment with the invariants, an ADR in
  `docs/decisions/` explaining why no safe alternative works, and a safe wrapper
  with tests.
- Lints live in `[workspace.lints]` (`Cargo.toml`): clippy `all` + `pedantic`,
  `missing_docs`. Fix the code; do not add `#[allow]` without a comment saying
  why the lint is wrong in that spot.
- Every module starts with `//!` (what it is, why it exists); every public item
  has `///`. Link items with `` [`Name`] `` — broken links fail `make check`.

### Web

- TypeScript strict + `noUncheckedIndexedAccess`; oxlint, Prettier, knip;
  unit tests with Vitest (`*.test.ts` next to the code).
- **No user-facing string in code.** Every text is a Fluent message in
  `locales/en-US` (default) and `locales/pt-BR`, used through `t(id, args)`.
  The server sends ids + arguments, never translated text.
- State comes from the server; `localStorage` only for per-browser preferences.
- **Componentize; never repeat markup.** Generic pieces live in `web/src/ui/`
  (Window, MenuList, Gauge, Button, Select, Checkbox, TextInput) and are used
  everywhere; a screen composes them. When the same markup or styling shows up
  twice, it becomes a component. Keep files small: one component per file,
  split a component when it grows past one clear job.
- Shared component styles in `web/src/ui/ui.css`; screen styles beside the
  screen (`battle/battle.css`).
- React rules enforced by oxlint: no `setState` synchronously inside effects;
  react to server events through `subscribe` from `useBattle`.
- Every interactive element tests need gets a `data-testid`.

### Comments

Explain **why**, never what, never history ("was X", "changed to Y"). History
goes to `docs/decisions/`; the current design to `PLAN.md`.

A comment must stay true when its code changes. `scripts/stale-comments.py`
lists comments whose code changed while they did not; Claude Code hooks
(`.claude/settings.json`) show each warning right after the edit and at the
end of a task. **Check every warning the moment it shows**: read the comment
against the code, fix it when it no longer tells the truth, leave it when it
still does. Never let one pass unread. `make check` prints the list too
(a warning, not a failure); `make stale-comments BASE=origin/main` reviews a
whole branch.

### Tests

- Rust unit tests in the same file (`#[cfg(test)] mod tests`): deleting code
  deletes its tests.
- Server tests that need Postgres use the development database
  (`http::tests::dev_database`, `TEST_DATABASE_URL` to point elsewhere):
  each writes rows of its own (`fresh_username`, `new_test_account`) and
  never clears a table.
- A test covers current behavior. Behavior removed → test removed.
  `#[ignore]`, `.skip`, `.only`, `.todo` fail `make check`.
- Name tests as the behavior: `rejects_a_port_that_is_not_a_number`.

## When a decision changes

The **same change** removes the old code, tests, content, translations and
comments; adds an ADR to `docs/decisions/`; and updates `PLAN.md` and this file.
`make check` (dead code, unused deps and exports, missing translations) must
prove nothing was left behind.

## Pending wiring (do it when the trigger happens)

- People start editing content by hand → generate JSON Schemas from the engine
  types (`schemars`) for editor autocomplete, checked for staleness like the
  protocol types.

## Utils

Generic helpers live in **`crates/utils`** (Rust) and **`web/src/utils/`**
(TypeScript). Reuse before writing:

1. **Before writing any helper, read the utils folder.** If something close
   exists, use it or extend it; never write a second function that does the
   same job.
2. **What goes there** (the usual criteria): a small, pure (or thin
   platform-wrapper) function that knows nothing about the game — no
   combatants, items, ticks, rules — and is needed in two or more places, or is
   a well-known general operation. Game logic stays in its domain module even
   when short (damage formulas stay in `engine/src/damage.rs`).
3. **No dumping ground:** one file/module per topic (`numbers`, `text`,
   `storage`, `fetch-json`), never `misc` or `helpers`.
4. **Descriptive names** that say what comes out: `clamp_to_u8`,
   `saturating_u16`, `percentOf`, `initialsOf`.
5. **Documentation is mandatory:** what it does, how (edge cases), and an
   example — Rust `# Examples` (a doctest, run by `cargo test`), TypeScript
   JSDoc `@example`. `make check` fails without them
   (`scripts/check-utils-docs.sh`, `web/scripts/check-utils-docs.ts`).
6. **Tested:** Rust by its doctests (plus unit tests when needed); TypeScript
   in `web/src/utils/*.test.ts` (Vitest).

## Sandbox

- Built only with the `sandbox` Cargo feature (`server/sandbox` → `engine/sandbox`).
  `make dev-server` and `make e2e` enable it; Docker builds it only when `.env`
  has `SANDBOX=true` (default `false`; localhost only, **never** in a published
  image).
- A new scenario is a JSON file in `sandbox/`; the server and `content-check`
  validate it at startup / check time. Prefer a scenario over manual setup when
  testing a mechanic.
- Two kinds (`crates/content/src/scenario.rs`): written out (an engine
  `Encounter`), or `{"campaign": …}` with campaign heroes and monsters by id,
  so balance changes show at once. A campaign hero may bring a Mastery build
  (`mastery`, on top of its own start), gear and gambits, and the monsters
  may be strengthened (`enemyPercent`, `enemyHpPercent`); `sandbox/elite-*.json` and
  `sandbox/miniboss-*.json` tune each Elite and Miniboss against a party of its map's level:
  `sandbox/mastery-*.json` test every skill of the four classes this way (`mastery-new-skills-*` the newest, at level 5) with
  `make sim` (the setup screen builds plain heroes). A campaign scenario (and `/sandbox`) opens
  the setup screen: heroes and their levels, monsters, bag and opening;
  `?level=N` presets the heroes' level (`--level` in `sim`); guests keep
  theirs. `sandbox/ch1-*.json` cover every chapter 1 fight, each hero in the gear a player has at that level. Wait is the
  sandbox's default time mode (`?time=active` for Active).

## Content rules

- The story is data: a new scene is a dialogue in `content/world/dialogues.json`
  plus its lines in `locales/*/story.ftl`; flags gate trails, nodes, events
  and talks. Run `make sim-campaign` after balance changes: the arc test fails
  if the bot can no longer finish it.
- A story change (a line, a scene, a name) updates `STORY.md` in the same
  change; an idea becomes canon only when the user approves it.
- Every date, age or "X years ago" is checked against the timeline in
  `STORY.md`; a line never reveals a fact before its "when the player finds
  out" moment.
- A save left in a place that no longer exists is moved to the main point
  (`hub`) of the last town it visited when loaded, so moving or dropping
  nodes is safe. Raise `epoch` in `content/world/start.json` (saves of
  another epoch start over) only when the story itself no longer fits old
  saves (flags that changed meaning).
- Nothing disappears from the map: a node or trail the story keeps closed
  shows in red, and trying it answers (the lacking tool, the trail's
  `closedScene`/`closedNotice`, or `notice-way-closed`).
- Lines follow the speaker's sheet in `STORY.md` (personality, values, voice),
  never the mood of the day; a character or region without a filled sheet gets
  one before its lines. A line that contradicts a sheet is flagged: it is
  either fixed or a deliberate arc change recorded in the sheet.

- Content is data: `content/` (game) and `sandbox/` (test scenarios). The engine
  never hard-codes an action, item or monster.
- Every action id needs `action-<id>`, every item `item-<id>`, every combatant
  name its message, in **every** locale (`content-check` enforces it).
- Names are our own. Never reuse names that belong to other games (no
  "Phoenix Down", no famous Limit names).

## Done means

1. `make check` is green.
2. `CLAUDE.md`, `PLAN.md` and ADRs reflect the change.
3. No leftovers: old code, stale comments, unused files, skipped tests.
