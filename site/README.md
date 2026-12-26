# OpenInventory site

The landing page at <https://openinventory.unsurf.sh>. Astro, plain CSS and about 8 KB of script. No UI framework.

```sh
cd site
pnpm install
pnpm dev          # http://localhost:4321
pnpm typecheck
pnpm build
```

## Where things are

- `src/data/site.config.ts` has the name, the links and the search and share texts.
- `src/data/sample/` is the sample account. Every number and item on the page comes from it.
- `src/components/<name>/` has one folder per part: markup in `.component.astro`, styles in `.css`, texts and constants in `.config.ts`.
- `src/lib/` has the logic: tabs, chart, trade-up maths, download links. The page is built with it, and the browser uses the same functions.
- `src/scripts/landing.ts` starts the script of each part.

The app views are drawn by hand in HTML. The app is written in Rust, has no web version and shares no code with them, so an app change does not show up here until someone makes it here too.

[DESIGN.md](DESIGN.md) has the design rules.

## Without JavaScript

The build writes the finished page, all rows and charts included. Tabs are links to their panels, and `src/components/no-script/` holds the styles that switch them when no script runs. Download buttons point at the releases page until the script finds the file for each system.

## Share picture

`public/og.jpg` is taken from the real page. Make it again after a change to the hero:

```sh
pnpm dev
node scripts/share-image.mjs
```

It needs Playwright's Chromium (`pnpm exec playwright install chromium`).

## Deploy

Vercel project settings: Root Directory `site`. `vercel.json` skips builds that do not touch `site/`.

Pictures and fonts belong in `src/assets/`. The build puts a hash in their names and serves them from `/_astro/`, which browsers cache for a year. Files in `public/` keep their name and Vercel's normal caching, so only put a file there when its address must stay the same.
