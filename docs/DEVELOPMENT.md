# Developing Monnoly

## Requirements

- Rust 1.85+ (`rustup`), Node 22+ with pnpm, Python 3 (test scripts).
- No database server: Monnoly uses SQLite (`data/monnoly.db`).

## Run

```bash
cargo run -p monnoly-server                    # API on http://127.0.0.1:8789, data in ./data
pnpm --dir web install
MONNOLY_API=http://127.0.0.1:8789 pnpm --dir web dev   # web app on http://localhost:5275
```

## Sandbox (keeps your own data safe)

A second server with its own data folder (`data-test/`) and build folder (`target-test/`):

```bash
MONNOLY_DATA_DIR=./data-test MONNOLY_BIND=127.0.0.1:8790 CARGO_TARGET_DIR=target-test cargo run -p monnoly-server
MONNOLY_API=http://127.0.0.1:8790 pnpm --dir web dev
scripts/reset-test.sh      # wipe the sandbox (stop its server first)
scripts/smoke.sh           # end-to-end API test against a fresh sandbox (53 checks)
scripts/pentest.sh         # attacker-style checks (72); run after smoke.sh (uses its account)
MONNOLY_BIN=target-test/debug/monnoly scripts/restore-drill.sh   # backup, restore, compare
python3 scripts/seed_demo.py  # or: a believable demo month in an empty sandbox (demo / demo-password-1)
```

The service worker (offline use, installing) exists only in a built app, so
to try it, build the web app and let the server serve it:

```bash
pnpm --dir web build
MONNOLY_DATA_DIR=./data-test MONNOLY_BIND=127.0.0.1:8789 MONNOLY_WEB_DIR=web/build CARGO_TARGET_DIR=target-prod cargo run -p monnoly-server
```

Stopping that server is a good stand-in for "no connection": months you
opened before still show from the cache.

## Checks

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir web check       # types, and every language has every string
pnpm --dir web test        # unit tests (amounts, totals, verdicts, filters)
docker build -f deploy/Dockerfile -t monnoly:test .   # the release image
```

The image can be checked the same way: run it on a spare port and point
`scripts/smoke.sh` and `scripts/pentest.sh` at it.

## Gotchas

- After editing a `.svelte.ts` store, restart the dev server if something
  looks stuck: hot reloading can leave two copies of a module's state.
- Amounts in the API are paise; `formatMoney` and `parseAmount` convert.

## Conventions

- Money is integer paise everywhere (`i64` in Rust, `number` in TypeScript). Never floats.
- Moments in time are stored as milliseconds since 1970 (`INTEGER`); months as `YYYY-MM` text.
- IDs are UUIDs (text).
- Every user-facing string goes through `t()`; English in `web/src/lib/i18n/en.ts` is the source of truth.
- Icons are Lucide (ISC licence).
- Work on a branch per feature; squash-merge into main once tests pass.

## Icons and website

- `python3 web/scripts/make-icons.py` draws the app icons (plum tile, month page, coin) into `web/static/`.
- The website is `docs/index.html`, served by GitHub Pages from `main:/docs`. Screenshots live in `docs/screenshots/` (WebP, from the seeded sandbox).
