# Rust rewrite

OpenInventory is moving from TypeScript (React, Node, Electron) to Rust. The TypeScript stays in
the tree as the reference until the Rust app matches it, then it is deleted in one PR.

## Rules

1. The TypeScript is the spec. Port what it does, including error strings, limits and ordering.
   If you find a bug in it, port the behaviour and list the bug in the PR.
2. Nothing on the user's disk or in their browser changes shape. The SQLite schema, the session
   files, the environment variables, the localStorage keys and the HTTP and SSE JSON stay
   byte-compatible. A user swaps the binary and keeps their data.
3. The rendered DOM stays the same: tags, order, classes, ARIA, text. `index.css` is reused.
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
| `oi-web`    | `src/routes`, `src/components`, browser parts of lib  | Leptos, client-side rendering, built by Trunk.                    |
| desktop     | `electron/`                                           | Tauri 2, runs `oi-server` in process.                             |

`oi-core` depends on no other crate here. `oi-steam` depends on `oi-core`. `oi-server` depends on
both. `oi-web` depends on `oi-core` only.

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
