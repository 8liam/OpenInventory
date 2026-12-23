# Rust rewrite

OpenInventory is moving from TypeScript (React, Node, Electron) to Rust. The TypeScript stays in
the tree as the reference until the Rust app matches it, then it is deleted in one PR.

## Rules

1. The TypeScript is the spec. Port what it does, including error strings, limits and ordering.
   If you find a bug in it, port the behaviour and list the bug in the PR. The few that are
   [fixed on purpose](#fixed-on-purpose) are listed below.
2. Nothing on the user's disk or in their browser changes shape. The SQLite schema, the session
   files, the environment variables, the localStorage keys and the HTTP and SSE JSON stay
   byte-compatible. A user swaps the binary and keeps their data.
3. The app looks and behaves the same: layout, spacing, colours, text, keyboard and focus order.
   The UI draws itself, so there is no DOM to compare and text is not pixel-identical. Judge it
   against the recorded pictures of the TypeScript app, in both themes and at all three widths.
4. Comments that explain why travel with the code.
5. When code replaces a specialist library, credit its authors: a line in the module's doc comment,
   a row in `CREDITS.md` and the library's licence in `licenses/`. Installers ship both.

## Fixed on purpose

Where the Rust app does something else than the TypeScript, because the original could lose the user
an item:

- **The next offer names the offer it gives up.** The app sends the id of the offer on the screen as
  `offerId` to `/api/terminals/next-offer`. The server compares it with the newest offer in its CS2
  session right before it sends, and answers 409 when they differ. Without `offerId` it does what the
  TypeScript does, so the recorded requests replay unchanged.
- **A request for an offer that Steam left unanswered is not repeated.** The TypeScript sends it again,
  which skips an offer nobody has seen if the first one went through late. The Rust server refuses with
  409, with or without `offerId`, until Steam has reported the Terminal's contents or a new session has
  loaded the inventory.
- **An unlock notice about another item does not confirm an activation.** The TypeScript takes any
  notice of that kind, also the late one of a Terminal activated before. The message
  (`CMsgGCItemCustomizationNotification`) is a list of item ids and the kind, and neither the protobuf
  nor `globaloffensive` says which items an unlock names. So the Rust server ignores a notice only when
  it names something else that was in the inventory before the activation, and not this Terminal. A late
  notice with ids the inventory does not know still confirms the wrong Terminal. A recorded notice of a
  real activation would settle whether the check can be stricter.
- **A move ends when the CS2 session does.** The TypeScript waits out the time limit of the item under way
  and goes on in the next session. The Rust server treats a lost session like a lost Steam connection: that
  item is not confirmed, nothing more is sent, and the items left are not counted. When Steam itself stayed
  connected, the units are read again in the next session.

Two more differ to keep a login or a computer safe:

- **Signing out deletes the saved login first.** When that fails, the account stays and a message says so.
  The TypeScript shows it as signed out, and the next start signs it in again.
- **A message from Steam is unpacked up to 64 MiB,** and never to more than the size it gives itself.

## Crates

| Crate       | Replaces                                              | Notes                                                             |
| ----------- | ----------------------------------------------------- | ----------------------------------------------------------------- |
| `oi-core`   | `src/lib/**` types, config and pure logic, `data/`    | No I/O, no clock.                                                |
| `oi-steam`  | `server/steam/`, `server/accounts/qr-login.ts`        | Own websocket client (`steam-vent` hides the raw EResult and has no QR sign-in), its protobuf types. Gateway trait plus real gateway. |
| `oi-server` | the rest of `server/`                                 | axum, rusqlite (bundled). Library plus the `openinventory` binary.|
| `oi-ui`     | `src/routes`, `src/components`, `electron/`           | GPUI. The desktop app. Runs `oi-server` in the same process.      |

`oi-core` depends on no other crate here. `oi-steam` depends on `oi-core`. `oi-server` depends on
both. `oi-ui` depends on `oi-core` and `oi-server`.

## The UI

The Rust app is a desktop app only: macOS, Windows and Linux. There is no browser version. `oi-ui`
draws with GPUI and runs `oi-server` in the same process. The views talk to it over loopback,
through the same HTTP and SSE API the TypeScript app has, so the recorded answers test both.
[ui.md](ui.md) has the patterns, and [desktop-shell.md](desktop-shell.md) how the app starts and what it takes over from
the Electron one.

An earlier plan had Leptos in the browser. That code is gone from the tree. The last version, with
every page, is at commit `6239ed2` (branch `rust/13-web-items`) in `crates/web`. Its state logic is
worth reading while porting a page; its components are not reused.

## Conventions

- Module paths mirror the TypeScript: `src/lib/items/export-csv.ts` becomes
  `crates/core/src/items/export_csv.rs`. Rust needs snake_case file names.
- One folder per component: `components/button/{mod,component,config}.rs`. Props live in the
  component signature. Constants, labels and class strings live in `config.rs`.
- Wire types use `#[serde(rename_all = "camelCase")]`. A field that is `null` in TypeScript is an
  `Option` that serialises as `null`. A field that is optional (`?`) is skipped when absent.
  String unions become enums with explicit serde names, never bare strings.
- Errors are `thiserror` enums. No `unwrap`, `expect` or `panic` outside tests (clippy denies them).
- No magic values in logic. They go in the module's `config.rs`.
- Time and randomness are passed in, so tests can fix them.

## Tests

- Port every existing TypeScript test that covers behaviour, with its literal expected values.
- `fixtures/golden/` holds output recorded from the TypeScript implementation. Rust must
  reproduce it. Goldens are recorded by running the old code and are never written by hand or
  regenerated from Rust.
- A test has to be able to fail. Break the code once and watch it go red before you trust it.
- No tests that only assert a constant equals itself, that a mock returns what it was told to, or
  that something renders without checking what.

## Parity checks

`scripts/parity/` runs a server on a fixed fixture and compares its answers and its pages with
those recorded from the TypeScript app. Only `scripts/parity/node/` and `fixture-*.ts` import the
app; everything else keeps working once the TypeScript is gone.

```sh
node scripts/parity/api.ts --check --server "<command>"
cargo run -p oi-ui --features fixture --example pictures -- --out <dir> --references <reference>
```

The first compares the server's answers. The second draws every ported state of the desktop app and
puts it next to the React app's picture; [ui.md](ui.md#pictures) says how to add a state. CI runs both.

The reference pictures are too big for git. `node scripts/parity/shots.ts --out <reference>` takes
them after a `vp build`, from any commit that still has the TypeScript. The `ui-pictures` job in
`rust.yml` does that for the states it needs and caches them until the React app or the fixture
changes. The parity workflow keeps a set of every state as the artifacts `shots-a` and `shots-b`, and
`scripts/parity/compare.ts` compares two such sets, DOM included.

**What the server under test has to do.** Besides the usual `OPENINVENTORY_*` it gets:

| Variable             | Meaning                                                                     |
| -------------------- | --------------------------------------------------------------------------- |
| `PARITY_CLOCK_MS`    | The time, always. 1794994200000, which is 2026-11-18T09:30:00Z. Timers run. |
| `PARITY_FIXTURE_DIR` | `fixtures/parity`. Feeds and catalog files are read from it, not fetched.   |
| `PARITY_SCENARIO`    | A key of `scenarios.json`. Picks the accounts and their state.              |

The data directory is ready when the server starts: `node scripts/parity/fixture.ts <scenario>
<dir>` builds one from `schema.sql`, `seed.sql`, `catalog/` and `price-books/`.

**The fixture gateway** replaces Steam. `gateway.json` has each account's items, units and Terminal
offers, and `scenarios.json` says how each account starts; its fields are described in
`fixture.types.ts`, and `node/gateway.ts` is the reference implementation:

- An account starts connected at revision 1. A `lazy` one is idle until `ensureConnected`.
- Every change adds one to the revision and notifies once, before the call returns.
- A transfer is checked like the real one (against the unit's `itemCount`), then stays running at 0.
  Cancelling finishes it, dismissing makes it idle.
- Activating a Terminal sets its expiry to seven days from now. The next offer advances the list
  and sets the points remaining. Reconnecting fails with `reconnectError` when there is one.
- `getWebCookies` always fails, so a history sync ends in an error.
