# Fixtures

Made-up accounts, and what the TypeScript app made of them. The logins in here are of no use anywhere.

**This was recorded once and cannot be recorded again.** The TypeScript app and the scripts that recorded it are gone
from the tree. Commit `0e82d69` is the last one with both. So do not edit these files, and do not write Rust's own
answers into them: a test that then passes would prove nothing.

## `golden/`: what the TypeScript app gave out

Recorded on 2026-12-22 from the commits below. The Rust code has to give the same.

| Folder or file | What it is | Recorded at |
| --- | --- | --- |
| `api/` | 403 requests to the server and its answers, in 38 suites | `2ca302a` |
| `core/logic/`, `core/wire/` | Results of the calculations, and the JSON of the shared types | `9b6c440` |
| `server/` | Parsed history pages, prices, statistics, and a database the app wrote | `e0e13de` |
| `steam/` | Frames of the Steam client, decoded items, QR codes | `a6aaabb` |
| `copy.json`, `format.json`, `theme.json` | The words, number formats and palettes | `25047d7` |
| `dom/` | The HTML of the pages. No test reads it | `fbec238` |
| `react.css` | The React app's stylesheet, `src/index.css`. The palettes are compared with it | as at `0e82d69` |

31 of the answers in `api/` are the web page and its files, which the server no longer has. The test expects for them what
the TypeScript server said without a web folder (`no-web-dir.json`). The recorded server had a password only when it was
given one, let any host in with it, and could be told more names of its own. Today's server always has a password and always
checks the host. So the replay signs in where the recording did not have to, and expects the refusal for five more hosts.
`crates/server/tests/http/golden.rs` has all of these changes and counts them.

## `parity/`: the made-up accounts

`gateway.json` has the items, units and offers of each account, and `scenarios.json` how each one starts. `schema.sql`
and `seed.sql` make the database, `catalog/`, `feeds/` and `price-books/` stand for the web. The tests, the pictures and
`--fixture` run on these. The golden answers belong to them, so a changed value here breaks those. `static-site/` is the
web page the answers above were recorded with. No test reads it.

Comments in the `.sql` files name scripts that are gone.

## `steam-community/`

`history-page.json` is a page of the inventory history as Steam sends it, with the profile's name replaced. It is for the parser in `crates/server/src/cases`.
