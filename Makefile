# RPG — entry points for running, developing and checking the project.
#
# Same convention as the other services on this machine:
#   make up    foreground, logs on screen, Ctrl+C stops
#   make up-d  same, in the background

SHELL   := /bin/bash
COMPOSE := docker compose -p rpg -f docker-compose.yml
DEV     := docker compose -p rpg-dev -f docker-compose.dev.yml
NETWORK := proxy_net
DEV_DATABASE_URL := postgres://rpg:rpg@127.0.0.1:5433/rpg

# rustup installs cargo in ~/.cargo/bin; make sure recipes find it even from a
# shell that has not loaded ~/.cargo/env.
export PATH := $(HOME)/.cargo/bin:$(PATH)

# sqlx checks queries at compile time against `.sqlx/` (committed), never a
# live database: builds work anywhere, even before the server has applied the
# migrations. `make sqlx-prepare` refreshes `.sqlx/` after changing a query.
export SQLX_OFFLINE := true
SQLX_ONLINE := SQLX_OFFLINE=false DATABASE_URL=$(DEV_DATABASE_URL)

# The backup container writes ./backups as the host user (see docker-compose.yml).
export HOST_UID := $(shell id -u)
export HOST_GID := $(shell id -g)

.PHONY: help network require-env up up-d down logs ps build \
        dev-db dev-db-down dev-server dev-web \
        check check-rust check-content check-web check-protocol check-skipped-tests check-utils-docs \
        check-sqlx fmt docs protocol-types sqlx-prepare sim sim-campaign e2e coverage stale-comments \
        sounds music

help:
	@echo "Run (production-like, http://127.0.0.1:8083):"
	@echo "  make up            build and run app + db + backup in the foreground"
	@echo "  make up-d          same, in the background"
	@echo "  make down          stop everything (data is kept)"
	@echo "  make logs          follow logs (LOGS=app|db|backup)"
	@echo "  make build         rebuild the image"
	@echo ""
	@echo "Develop (hot reload):"
	@echo "  make dev-db        start the development database (127.0.0.1:5433)"
	@echo "  make dev-server    run the server with cargo (http://127.0.0.1:3000)"
	@echo "  make dev-web       run the client with Vite (http://127.0.0.1:5173)"
	@echo "  make dev-db-down   stop the development database"
	@echo ""
	@echo "Quality:"
	@echo "  make check         everything that must pass before a change is done"
	@echo "  make fmt           format Rust and web code"
	@echo "  make docs          build and open the code documentation"
	@echo "  make e2e           build the client and run the browser tests (Playwright)"
	@echo "  make coverage      test coverage of the Rust crates and the client's logic"
	@echo "  make stale-comments comments whose code changed without them (BASE=origin/main)"
	@echo "  make protocol-types  regenerate TypeScript types from crates/protocol"
	@echo "  make sqlx-prepare  refresh .sqlx/ after changing a database query"
	@echo ""
	@echo "Battle simulator (AI vs AI on a sandbox scenario):"
	@echo "  make sim           one battle, full log (SEED=42 SCENARIO=sandbox/battle-basic.json)"
	@echo "  make sim RUNS=1000 summary over many seeds"
	@echo "  make sim-campaign  a bot plays the campaign's first arc (RUNS=5 for a summary per seed)"
	@echo ""
	@echo "Audio (rendered by the sound-composer, COMPOSER=$(COMPOSER)):"
	@echo "  make sounds        render audio/effects.json into web/public/sfx"
	@echo "  make music         export every piece the content plays into web/public/music"

# --- Run ----------------------------------------------------------------------

# External network shared with the my-server proxy; created if missing.
network:
	@docker network inspect $(NETWORK) >/dev/null 2>&1 || docker network create $(NETWORK) >/dev/null

require-env:
	@test -f .env || (echo "Missing .env: cp .env.example .env and set POSTGRES_PASSWORD" && exit 1)

up: network require-env
	$(COMPOSE) up --build

up-d: network require-env
	$(COMPOSE) up --build -d

down:
	$(COMPOSE) down

logs:
	$(COMPOSE) logs -f --tail=100 $(LOGS)

ps:
	$(COMPOSE) ps

build: require-env
	$(COMPOSE) build

# --- Develop ------------------------------------------------------------------

dev-db:
	$(DEV) up -d --wait

dev-db-down:
	$(DEV) down

dev-server:
	DATABASE_URL=$(DEV_DATABASE_URL) WEB_DIR=web/dist cargo run --features sandbox --bin rpg-server

dev-web:
	cd web && npm run dev

# --- Quality ------------------------------------------------------------------

check: check-rust check-sqlx check-content check-protocol check-web check-skipped-tests check-utils-docs
	@./scripts/stale-comments.py
	@echo ""
	@echo "make check: all green."

# The server's tests write accounts and saves of their own on the development
# database (started here); none clears a table.
check-rust: dev-db
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
	cargo test --workspace --all-features --locked --quiet
	cargo machete
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --document-private-items --locked --quiet

# Needs the development database (started here): migrations applied, every
# query checked against it, `.sqlx/` up to date.
check-sqlx: dev-db
	$(SQLX_ONLINE) cargo sqlx migrate run
	$(SQLX_ONLINE) cargo sqlx prepare --workspace --check -- --all-targets --all-features

check-content:
	cargo run --quiet --locked -p content --bin content-check

check-protocol:
	./scripts/check-protocol-types.sh

check-web:
	cd web && npm run --silent check

check-skipped-tests:
	./scripts/check-no-skipped-tests.sh

check-utils-docs:
	./scripts/check-utils-docs.sh

# A warning list to review, never a failure (CLAUDE.md, "Comments").
BASE ?= HEAD
stale-comments:
	@./scripts/stale-comments.py $(BASE)

# Browser tests: Playwright starts the server with the sandbox feature itself,
# on the development database.
e2e: dev-db
	cd web && npm run --silent build && npx playwright test

# Line coverage of the unit tests: Rust (cargo-llvm-cov, report in
# target/llvm-cov/html) and the client's .ts logic (web/coverage). The
# browser tests are not counted.
coverage: dev-db
	@command -v cargo-llvm-cov >/dev/null || { echo "Needs cargo-llvm-cov: rustup component add llvm-tools-preview && cargo install cargo-llvm-cov --locked"; exit 1; }
	cargo llvm-cov --workspace --all-features --locked --html
	cargo llvm-cov report --summary-only | tail -1
	cd web && npm run --silent coverage

fmt:
	cargo fmt --all
	cd web && npm run --silent format

docs:
	cargo doc --workspace --no-deps --document-private-items --open

sqlx-prepare: dev-db
	$(SQLX_ONLINE) cargo sqlx migrate run
	$(SQLX_ONLINE) cargo sqlx prepare --workspace -- --all-targets --all-features

protocol-types:
	cargo test --quiet -p protocol

SEED     ?= 42
RUNS     ?= 1
SCENARIO ?= sandbox/battle-basic.json

sim:
	cargo run --quiet --release -p sim -- --scenario $(SCENARIO) --seed $(SEED) --runs $(RUNS) $(if $(LEVEL),--level $(LEVEL))

sim-campaign:
	cargo run --quiet --release -p sim -- --campaign --seed $(SEED) --runs $(RUNS)

# The sound-composer renders the game's audio with its GeneralUser GS
# SoundFont: the effects from audio/effects.json (versioned here), the music
# from the composer's own songs/ (each piece's id is what content names).
COMPOSER ?= ../../sound-composer
MUSIC_IDS = $(shell grep -rhoE '"music": *"[a-z0-9-]+"' content | sed -E 's/.*"([a-z0-9-]+)"$$/\1/' | sort -u)

sounds:
	cd $(COMPOSER) && npm run --silent export-effects -- $(CURDIR)/audio/effects.json --out $(CURDIR)/web/public/sfx $(EFFECTS)

music:
	cd $(COMPOSER) && npm run --silent export -- $(MUSIC_IDS) --out $(CURDIR)/web/public/music
