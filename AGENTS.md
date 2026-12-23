# Repository rules

## Before you push

The app is the Rust workspace in `crates/`. The landing site in `site/` builds on its own, with its own
packages, and imports nothing from outside `site/`. Its demos run on copies in `site/src/app-ui/`, so an app
change does not reach the site. Run the checks for the part you changed:

```sh
# app
cargo fmt --all --check
cargo clippy --workspace --all-targets --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture -- -D warnings
cargo test --workspace --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture

# site (install first in a fresh worktree)
cd site && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build
```

- Don't import from the repo root in `site/`. Copy the file into `site/src/app-ui/` instead.
- `fixtures/golden` and `fixtures/parity` were recorded from the TypeScript app and cannot be recorded again.
  Don't edit them to make a test pass. [fixtures/README.md](fixtures/README.md) says what is in them.
- Read [docs/rust/architecture.md](docs/rust/architecture.md) before you change the app.
