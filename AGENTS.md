# Repository rules

## Before you push

The app is the Rust workspace in `crates/`. The landing site in `site/` builds on its own, with its own
packages, and imports nothing from outside `site/`. Its demos run on copies in `site/src/app-ui/`, so an app
change does not reach the site. Run the checks for the part you changed:

```sh
# app
cargo fmt --all --check
scripts/queued.sh cargo clippy --workspace --all-targets --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture -- -D warnings
scripts/queued.sh cargo test --workspace --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture

# site (install first in a fresh worktree)
cd site && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build
```

- Put `scripts/queued.sh` before every `cargo` command that compiles. Several agents often work on one machine, each
  in its own worktree, and it lets one of them build at a time. Six builds at once took the load of a 12-core Mac
  to 210.
- While you work, test only the crate you changed (`-p oi-core`) or the one test. Run the lines above once,
  before you push.
- Collect your changes and push once. Every push to a pull request that touches the app starts about an hour of
  CI on three systems, and cancels the run before it.
- Leave the pictures of every state and release builds to CI. For a picture of your own change, use `--only <state>`.
- Don't share a `CARGO_TARGET_DIR` between worktrees. Cargo took one worktree's `oi-core` for another's.
- Don't import from the repo root in `site/`. Copy the file into `site/src/app-ui/` instead.
- `fixtures/golden` and `fixtures/parity` were recorded from the TypeScript app and cannot be recorded again.
  Don't edit them to make a test pass. [fixtures/README.md](fixtures/README.md) says what is in them.
- Read [docs/rust/architecture.md](docs/rust/architecture.md) before you change the app.
