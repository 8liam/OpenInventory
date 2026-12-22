# Repository rules

## Before you push

The landing site in `site/` builds on its own and imports nothing from outside `site/`. Its demos
run on a copy of the app's UI in `site/src/app-ui/`, so an app change does not reach the site.
Run the checks for the part you changed:

```sh
# app
vp check && pnpm test && pnpm build

# site (separate lockfile, install first in a fresh worktree)
cd site && pnpm install --frozen-lockfile && pnpm typecheck && pnpm build
```

- Don't import from the repo root in `site/`. Copy the file into `site/src/app-ui/` instead.
