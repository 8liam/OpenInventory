# Desktop app performance and UI audit

Started 2026-12-10 against commit `5123784`.

## Machine

Apple M6, 32 GB, macOS 27.0.1, 1920x1080 at 60 Hz. Electron 45.0.0, Node 26.15.0.

## How to run it

```sh
pnpm build
node scripts/perf/bench.ts --catalog-db "<a copy of openinventory.db>" --slim-catalog --out result.json
```

`--catalog-db` supplies the cached item catalog, so a run needs no network. Copy the database
first and never point the benchmark at your live data folder. It opens real app windows, so leave
them alone while it runs. `--slim-catalog` stores the catalog as the new app caches it. Leave it
off to measure the first launch after an upgrade, or to run an old commit with `--root`.
`PERF_UNITS=10` turns on the large-inventory run (11,000 items).

The benchmark in `scripts/perf/` bundles the real server and Electron shell, with Steam replaced by
a fake gateway that makes a seeded, repeatable inventory. Prices and value history are made up.
The app window can only reach `127.0.0.1`, so item images show as broken in screenshots and image
decode cost is not measured.

## Scoring

The score is out of 100: 70 points for performance and 30 for UI bugs. The thresholds below were
fixed before the first baseline run and have not been changed.

The bug half is capped at zero, so a baseline with more than 30 points of bugs cannot go lower.

| Metric                                   | Points | Full marks at | Zero at |
| ---------------------------------------- | ------ | ------------- | ------- |
| Server cold start                        | 10     | 300 ms        | 2000 ms |
| App launch to dashboard                  | 12     | 1000 ms       | 4000 ms |
| Items API, warm median                   | 8      | 30 ms         | 250 ms  |
| Dashboard API, warm median               | 6      | 30 ms         | 250 ms  |
| Trade-up finder API, median              | 3      | 100 ms        | 1000 ms |
| Page switch, median                      | 6      | 100 ms        | 600 ms  |
| Search keystroke to updated results, p95 | 8      | 50 ms         | 200 ms  |
| Scroll frame time, p95                   | 6      | 18 ms         | 50 ms   |
| Startup JS, gzip                         | 4      | 150 KB        | 500 KB  |
| Server memory (RSS)                      | 4      | 150 MB        | 600 MB  |
| Renderer JS heap                         | 3      | 50 MB         | 200 MB  |

UI bugs start at 30 points. Each open, verified bug costs 6 (high), 3 (medium) or 1 (low).

"% faster" means `(old - new) / old`.

## Result

| Inventory    | Before     | Round 1    | Round 2 (now) |
| ------------ | ---------- | ---------- | ------------- |
| 3,000 items  | 66.7 / 100 | 97.5 / 100 | 98.5 / 100    |
| 11,000 items | 62.0 / 100 | 94.6 / 100 | 98.3 / 100    |

Round 1 was the bug fixes plus a first speed pass. Round 2 was speed only: cached item responses,
a faster catalog start, an earlier window, and lighter search renders. It took 11,000 items past
95, mostly because server memory halved.

The bug half was already at 30 after round 1, so round 2 shows up only in the performance half:
67.5 to 68.5 of 70 at 3,000 items, and 64.6 to 68.3 at 11,000.

## Old and new speed, 3,000 items

Old is `5123784`. Round 1 and round 2 are this branch before and after the speed round. All three
columns come from one fresh run: three rounds, rotating old, round 1 and round 2, each figure the
middle of three. Lower is better. The last column compares old with round 2.

| Metric                  | Old         | Round 1      | Round 2      | % faster or smaller |
| ----------------------- | ----------- | ------------ | ------------ | ------------------- |
| Items API               | 34.6 ms     | 16.3 ms      | 1.7 ms       | 95% (20x)           |
| Watchlist API           | 6.0 ms      | 6.0 ms       | 0.3 ms       | 95% (20x)           |
| Dashboard API           | 8.7 ms      | 8.0 ms       | 2.3 ms       | 74%                 |
| Trade-up finder API     | 17.3 ms     | 14.6 ms      | 8.7 ms       | 50%                 |
| First paint             | 770 ms      | 606 ms       | 407 ms       | 47%                 |
| App launch to dashboard | 774 ms      | 620 ms       | 421 ms       | 46%                 |
| Server cold start       | 342 ms      | 208 ms       | 193 ms       | 44%                 |
| Server memory           | 439 MB      | 405 MB       | 294 MB       | 33%                 |
| Startup JS (gzip)       | 168 KB      | 156 KB       | 156 KB       | 7%                  |
| Search keystroke (p95)  | 40.4 ms     | 42.5 ms      | 39.8 ms      | no change           |
| Page switch             | 32.4 ms     | 32.4 ms      | 32.4 ms      | no change           |
| Scroll frame (p95)      | 18.6 ms     | 18.6 ms      | 18.6 ms      | no change           |
| Renderer heap           | 17.5 MB     | 17.5 MB      | 18.1 MB      | 3% bigger           |
| Items response size     | 600 KB gzip | 3.4 MB plain | 3.4 MB plain | bigger on purpose   |

How to read the API rows: the bench asks for the same data several times, so round 2 mostly
measures a cache hit. The first request after an inventory change still builds the response, at
about the round 1 cost. Cache entries are dropped whenever the inventory or prices change.

The desktop app talks to its server over loopback, so it skips gzip. Docker and other remote
installs keep gzip as before.

Search barely moved in the real app. The render work it saves is small next to layout at these
sizes. Unit tests show the saved work, the bench does not.

## Old and new speed, 11,000 items

| Metric                  | Old     | Round 1 | Round 2 | % faster or smaller |
| ----------------------- | ------- | ------- | ------- | ------------------- |
| Watchlist API           | 21.3 ms | 20.8 ms | 0.5 ms  | 98% (43x)           |
| Items API               | 120 ms  | 61 ms   | 4.8 ms  | 96% (25x)           |
| Dashboard API           | 26.2 ms | 25.4 ms | 4.7 ms  | 82%                 |
| Server memory           | 665 MB  | 622 MB  | 322 MB  | 52%                 |
| Trade-up finder API     | 54.8 ms | 52.1 ms | 28.9 ms | 47%                 |
| App launch to dashboard | 861 ms  | 677 ms  | 474 ms  | 45%                 |
| First paint             | 765 ms  | 620 ms  | 427 ms  | 44%                 |
| Server cold start       | 346 ms  | 210 ms  | 196 ms  | 43%                 |
| Search keystroke (p95)  | 51.3 ms | 51.5 ms | 45.8 ms | 11%                 |
| Renderer heap           | 41.7 MB | 41.7 MB | 45.1 MB | 8% bigger           |

The heap grows because the items page now keeps the sort order and search text between renders.

## First launch after upgrading

Measured in round 1. The catalog cached by the old version is rewritten in its smaller form once.
In round 1 that rewrite ran during start-up:

| 3,000 items             | Old    | New, first launch | New, later launches |
| ----------------------- | ------ | ----------------- | ------------------- |
| Server cold start       | 349 ms | 369 ms            | 208 ms              |
| App launch to dashboard | 777 ms | 767 ms            | 620 ms              |
| Server memory           | 439 MB | 609 MB            | 405 MB              |

Round 2 moves the rewrite to 10 seconds after start, so the first launch should start as fast as
later ones. That was not measured again.

## What changed for speed

Round 1:

- The server keeps and caches only the item catalog fields it reads.
- The desktop app turns off gzip on its local server (`OPENINVENTORY_COMPRESSION=off`).
- Two data-file schemas moved to `zod/mini`, which drops full zod from the startup bundle.

Round 2:

- Collected items are kept per account and scope, and the `/api/items` body is kept ready to send
  (`server/items/collect-cache.ts`). Dashboard, watchlist and finder reuse the collected items.
- Cached catalog rows that are already slim skip the projection step, and new rows are stored
  ASCII-escaped so they parse faster. Each cached file records the field list it was cut with, so
  a later field change refetches instead of reading rows that lack the field.
- The window opens while the server boots, and the server poll runs every 10 ms instead of waiting
  for the first long tick.
- The items page memoises rows, reuses the sort order when only the filter changes, and caches each
  item's search text.

## Loop log

Scores are at 3,000 items.

| Step                                   | Performance (of 70) | Open bug points | Total |
| -------------------------------------- | ------------------- | --------------- | ----- |
| 0. Baseline                            | 66.7                | 36 known        | 66.7  |
| 1. Speed work and first 14 bugs        | 68.0                | 0 known         | 98.0  |
| 2. Second sweep finds 5 more           | 68.0                | 16              | 82.0  |
| 3. Those fixed, final interleaved runs | 67.5                | 0 known         | 97.5  |
| 4. Speed round (round 2)               | 68.5                | 0 known         | 98.5  |

Two diff reviews also caught three faults in the round 1 fixes themselves (a storage loading state
that could stick in two ways, and a failed cache rewrite emptying the item catalog). All three are
fixed with tests and are not counted above. The round 2 review found no stale-data faults and two
small gaps, both fixed: quitting during boot left the server running, and cached catalog rows had
no record of their field list.

The baseline also had the 16 points found in step 2, but its bug half was already at zero. Step 1
used a faster JSON gzip level and a single run per build. Both were replaced in step 3.

## UI bugs found and fixed

19 bugs, from two code sweeps and screenshots of the running app.

| #   | Severity | Bug                                                            |
| --- | -------- | -------------------------------------------------------------- |
| 1   | High     | "Inspect in game" does nothing in the desktop app              |
| 2   | High     | Playing a highlight video also toggles row selection           |
| 3   | High     | Theme, currency and organiser rules reset on every relaunch    |
| 4   | Medium   | Move controls vanish when the selection changes location       |
| 5   | Medium   | Cancel button stays stuck on "Cancelling..." for the next move |
| 6   | Medium   | macOS window cannot be dragged on sign-in and loading screens  |
| 7   | Medium   | Data stays stale after minimising during a refetch             |
| 8   | Medium   | Trade-up finder shows old contracts after a filter change      |
| 9   | Medium   | A crashed local server is never restarted                      |
| 10  | Medium   | Status text is unreadable in several palettes                  |
| 11  | Medium   | Chart colours fade into cards in non-default palettes          |
| 12  | Medium   | History chart repeats axis labels                              |
| 13  | Low      | A loading storage unit claims to be empty                      |
| 14  | Low      | Switching units keeps the old scroll position                  |
| 15  | Low      | Renaming a unit by keyboard loses focus                        |
| 16  | Low      | Terminal expiry countdown never updates                        |
| 17  | Low      | Failed images show broken glyphs and stretch trade-up rows     |
| 18  | Low      | Storage unit capacity wraps onto two lines                     |
| 19  | Low      | One account's sign-in error shows under the next               |

Checked in the running app: settings surviving a relaunch (3), the server coming back after being
killed twice (9), the window at 960x640, the Solarized palettes, and that Electron reports an
inspect link in the exact form the new allow list accepts. Tests cover the others.

## Behaviour changes to know about

- If the local server dies three times in quick succession, the app shows an error and quits.
- A unit card with little room shows fewer thumbnails.
- A failed cancel now says so.
- Several palette colours moved to reach 4.5:1 contrast. Solarized light and One light now use dark
  text on their accent colour.
- The window appears during server boot, blank in the app's background colour, about 200 ms
  before the UI loads. If the server fails to start, the error dialog shows over that blank window.

## Not measured or not checked

- Real Steam sign-in, moves, and the Steam client actually opening an inspect link.
- Item images over the network, and their decode cost.
- Windows, Linux, packaged builds and Docker.
- Most palettes by eye. Their contrast is checked by tests.
- Real Steam module load time. The bench swaps in a fake Steam gateway. The real build loads
  `steam-user`, `globaloffensive` and `steam-session` at start, about 110 ms more on this machine.
  Loading them lazily is the next start-up lever.
- Quitting during boot. The fix is covered by review, not observed.
- Memory with many accounts. The item cache holds up to 16 entries, about 8 MB each at 11,000
  items.
- A third bug sweep. "No known bugs" is not "no bugs".
