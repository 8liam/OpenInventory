# Contributing

Thanks for helping out! Branch off `develop`, open the PR against `develop`; `main` is only updated by merging `develop`.

## Setup

The [Develop section](README.md#develop) of the README says what to install. Before you push:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture -- -D warnings
cargo test --workspace --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture
```

CI runs these on every pull request that touches the app, the tests of the app on all three systems. The job
`ui-pictures` draws every page and uploads the pictures, so look at yours there. The landing page has checks
of its own, in [AGENTS.md](AGENTS.md).

## Commits

Use [conventional commits](https://www.conventionalcommits.org): `feat(scope): ...`, `fix(scope): ...`, `chore`, `docs`, and so on. They say which version comes next: a `feat` raises the minor version, `!` or a `BREAKING CHANGE:` footer the major, and anything else the patch.

## Pull requests

Keep them small and focused, describe what you verified, and don't commit secrets, `.env` files or build output.

## Releases

A release is made from a tag. Push one like `v1.2.3` on `main`, with a version above the newest release:
installed apps only update to a higher one. [The workflow](.github/workflows/release.yml) tests, builds and
tries the packages, and publishes them when all of that worked. Merging publishes nothing.
[docs/rust/desktop.md](docs/rust/desktop.md#releases) has the details.

## License

By contributing you agree your work is licensed under the project's [PolyForm Noncommercial 1.0.0](LICENSE) license.
