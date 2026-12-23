# Architecture

OpenInventory is a desktop app for macOS, Windows and Linux, written in Rust. It was a TypeScript app before
(React, Node, Electron). The last commit with that code is `0e82d69`, and version 0.11.0 is the last release made from
it. Paths like `src/lib/...` or `server/...` in older pull requests are from there.

## Rules

1. Nothing on the user's disk changes shape without a way over: the SQLite schema, the session files, the keys
   in `app-settings.json`, and the store of the Electron app that they are taken from. The recorded JSON of
   the server's HTTP and SSE answers holds the types that both sides share.
2. The app looks and behaves as the TypeScript one did, unless somebody decides otherwise. What the two do
   differently on purpose is listed below and in [ui.md](ui.md).
3. Comments say why.
4. When code replaces a specialist library, credit its authors: a line in the module's doc comment, a row in
   `CREDITS.md` and the library's licence in `licenses/`. The packages have both.

## Fixed on purpose

Where the app does something else than the TypeScript one did, because the original could lose the user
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

| Crate       | What it has                                              | Notes                                                             |
| ----------- | -------------------------------------------------------- | ----------------------------------------------------------------- |
| `oi-core`   | Types, configuration and calculations, and `data/`       | No I/O, no clock.                                                 |
| `oi-steam`  | Signing in, the connection to Steam, the Game Coordinator | Own websocket client (`steam-vent` hides the raw EResult and has no QR sign-in), its protobuf types. Gateway trait plus real gateway. |
| `oi-server` | The API, the database, prices and history                | axum, rusqlite (bundled). A library: the app and the tests run it in their own process. |
| `oi-ui`     | The app: window, pages, updates                          | GPUI. Runs `oi-server` in the same process.                       |

`oi-core` depends on no other crate here. `oi-steam` depends on `oi-core`. `oi-server` depends on
both. `oi-ui` depends on `oi-core` and `oi-server`.

## The app and its server

There is no browser version. The views talk to the server over loopback, through the HTTP and SSE API the
TypeScript app had, so the recorded answers still test it. [ui.md](ui.md) has the patterns of the views,
[desktop-shell.md](desktop-shell.md) how the app starts and what it takes over from the Electron one, and
[desktop.md](desktop.md) the packages, updates and releases.

The server listens on `127.0.0.1` only. Any program and any website on the machine can still send it requests,
so it checks each one:

- Without the password it answers 401. The app makes a new random one at each start and keeps it in memory.
- `host_guard.rs` refuses a `Host` that is not the machine itself or a local name, against DNS rebinding.
- A change has to be JSON, and a browser that names an `Origin` has to name this server.
- A request target that is not a plain path is refused before any route sees it.

They are not left over from the web version. Keep them, and keep `crates/server/tests/http/security.rs` red without them.

## Conventions

- One folder per component: `components/button/{mod,component,config}.rs`. Props live in the
  function's signature. Constants and labels live in `config.rs`.
- Wire types use `#[serde(rename_all = "camelCase")]`. A value that may be missing is an
  `Option` that serialises as `null`, or is skipped where the recorded JSON leaves it out.
  String unions become enums with explicit serde names, never bare strings.
- Errors are `thiserror` enums. No `unwrap`, `expect` or `panic` outside tests (clippy denies them).
- No magic values in logic. They go in the module's `config.rs`.
- Time and randomness are passed in, so tests can fix them.

## Tests

[test-cases.md](test-cases.md) lists what a user can do and what tests it.

- `fixtures/golden/` has what the TypeScript app gave out, and the Rust code has to give the same.
  [fixtures/README.md](../../fixtures/README.md) says what is there. It cannot be recorded again, so do not change
  it to make a test pass. When the behaviour changes on purpose, write the new expectation in a test.
- A test has to be able to fail. Break the code once and watch it go red before you trust it.
- No tests that only assert a constant equals itself, that a mock returns what it was told to, or
  that something renders without checking what.

## The made-up accounts

With the `fixture` feature the app runs without Steam and the web:

```sh
OPENINVENTORY_DATA_DIR=$(mktemp -d) \
  cargo run -p oi-ui --features fixture -- --fixture fixtures/parity --scenario main
```

The time is always 1794994200000, which is 2026-11-18T09:30:00Z, while timers run. Prices and the item catalog
come from files. The database is made from `schema.sql` and `seed.sql`. A package never has this feature.

The fixture gateway replaces Steam. `gateway.json` has each account's items, units and Terminal
offers, and `scenarios.json` says how each account starts:

- An account starts connected at revision 1. A `lazy` one is idle until `ensure_connected`.
- Every change adds one to the revision and notifies once, before the call returns.
- A transfer is checked like the real one (against the unit's `itemCount`), then stays running at 0.
  Cancelling finishes it, dismissing makes it idle.
- Activating a Terminal sets its expiry to seven days from now. The next offer advances the list
  and sets the points remaining. Reconnecting fails with `reconnectError` when there is one.
- Web cookies always fail, so a history sync ends in an error.
