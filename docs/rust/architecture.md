# Rust rewrite

OpenInventory is moving from TypeScript (React, Node, Electron) to Rust. The TypeScript stays in
the tree as the reference until the Rust app matches it, then it is deleted in one PR.

## Rules

1. The TypeScript is the spec. Port what it does, including error strings, limits and ordering.
   If you find a bug in it, port the behaviour and list the bug in the PR.
2. Nothing on the user's disk or in their browser changes shape. The SQLite schema, the session
   files, the environment variables, the localStorage keys and the HTTP and SSE JSON stay
   byte-compatible. A user swaps the binary and keeps their data.
3. The app looks and behaves the same: layout, spacing, colours, text, keyboard and focus order.
   The UI draws itself, so there is no DOM to compare and text is not pixel-identical. Judge it
   against the recorded pictures of the TypeScript app, in both themes and at all three widths.
4. Comments that explain why travel with the code.
5. When code replaces a specialist library, credit its authors: a line in the module's doc comment,
   a row in `CREDITS.md` and the library's licence in `licenses/`. Installers and the Docker image
   ship both.

## Crates

| Crate       | Replaces                                              | Notes                                                             |
| ----------- | ----------------------------------------------------- | ----------------------------------------------------------------- |
| `oi-core`   | `src/lib/**` types, config and pure logic, `data/`    | Builds for native and wasm. No I/O, no clock, no browser.         |
| `oi-steam`  | `server/steam/`, `server/accounts/qr-login.ts`        | Own websocket client (`steam-vent` hides the raw EResult and has no QR sign-in), its protobuf types. Gateway trait plus real gateway. |
| `oi-server` | the rest of `server/`                                 | axum, rusqlite (bundled). Library plus the `openinventory` binary.|
| `oi-ui`     | `src/routes`, `src/components`, `electron/`           | GPUI. One set of views for the desktop app and the browser.       |
| `oi-web`    |                                                       | The first attempt, in Leptos. Deleted once `oi-ui` covers it.     |

`oi-core` depends on no other crate here. `oi-steam` depends on `oi-core`. `oi-server` depends on
both. `oi-ui` depends on `oi-core`, and on `oi-server` only in the desktop build.

## The UI

`oi-ui` is one GPUI app with two targets. On the desktop it draws natively and runs `oi-server` in
the same process. In the browser, which is also what the Docker image serves, it is WebAssembly
drawing to a canvas, and it needs WebGPU or WebGL2. Both talk to the server through the same HTTP
and SSE API, so a view never knows which one it is in. What differs (storage, opening links,
downloads, the clock) sits behind one small platform module. [ui.md](ui.md) has the patterns.

This replaces an earlier plan of Leptos in the browser and Tauri on the desktop. `docs/rust/web.md`
describes that Leptos code. Its state logic is worth reading while porting a page; its components
are not reused.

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
node scripts/parity/shots.ts --out .cache/parity/rust --server "<command>" --web-dir <dir>
node scripts/parity/compare.ts <reference> .cache/parity/rust
```

The reference pictures are too big for git. The parity workflow keeps them as the artifacts
`shots-a` and `shots-b`, and they can be recorded again from any commit that still has the
TypeScript with `shots.ts --out <dir>` after a `vp build`. `compare.ts` also compares DOM dumps.
That part applies to the TypeScript app only, since `oi-ui` has no DOM.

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
