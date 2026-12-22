# OpenInventory site

The landing page at <https://openinventory.unsurf.sh>. Astro, with the **app's UI** running on sample data.

```sh
cd site
pnpm install
pnpm dev          # http://localhost:4321
pnpm typecheck
pnpm build
```

## How the demos work

`src/app-ui/` is a verbatim copy of the app files the demos reach, in the app's own layout (`src/app-ui/src/`, `src/app-ui/data/`). `~` points at `src/app-ui/src/`. Nothing is imported from outside `site/`, so an app change does not show up here until someone copies it.

- `plugins/app-source.ts` applies the landing-only patches listed in `plugins/app-source.config.ts` at build time. If a patch no longer matches the copy, the build fails and names the patch.
- `src/mock/data/` is the sample account, typed with the app's own types, so a breaking type change fails `pnpm typecheck`.
- `src/mock/data/storage-client.mock.ts` replaces the app's `storage.client` (it would call the local server) and `src/mock/stubs/` replaces the router.
- `src/mock/demo/` composes the app's components into the five views.

The site is its own pnpm workspace (`pnpm-workspace.yaml`) and has its own dependencies. A new library imported by a copied component must be added to `package.json` here.

## Deploy

Vercel project settings: Root Directory `site`. `vercel.json` skips builds that do not touch `site/`.

### Static asset caching

`/_astro/`, `/fonts/`, and `/demo/` have one-year immutable browser caching. Files in
these directories must have content-hashed names: never replace bytes at an existing
URL. Demo thumbnails are named by `scripts/fetch-item-images.mjs`; when replacing a
font, use the first 12 hex characters of its SHA-256 and update both the font-face
URL and matching preload. The glow skins resolve URLs from the demo manifest.
HTML, robots, sitemaps, and unversioned root assets retain Vercel's revalidation
policy so deployments can update them immediately.
