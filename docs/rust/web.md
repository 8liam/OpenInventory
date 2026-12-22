# The web app in Rust

`crates/web` (`oi-web`) is the React app in Leptos 0.8, rendered in the browser and built by Trunk
without Node. This page is for whoever ports the next page or component. The rules in
[architecture.md](architecture.md) apply here too: the TypeScript is the spec, and the DOM stays
the same.

## Build and test

Run these in `crates/web`:

```sh
trunk build                                              # dev build into dist/
trunk serve                                              # port 5173, sends /api to 127.0.0.1:4174
cargo test -p oi-web --lib                               # pure logic, native
cargo clippy -p oi-web --target wasm32-unknown-unknown --all-targets
TZ=Etc/GMT-10 WASM_BINDGEN_TEST_TIMEOUT=300 CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
  cargo test -p oi-web --test browser --target wasm32-unknown-unknown -- select   # in Chrome
```

The browser tests need `wasm-bindgen-test-runner` 0.2.130 and a chromedriver that matches your
Chrome (`CHROMEDRIVER=/path`). CI runs all of them in the `web-test` job and prints the size of the
release build. Do not build for release on your own machine.

Trunk downloads Tailwind itself. Tailwind finds classes by reading the Rust files as text, so every
class must appear whole in a literal. `format!("text-{tone}")` produces no CSS.

## Where things go

| Path                                | Holds                                                           |
| ----------------------------------- | --------------------------------------------------------------- |
| `src/routes/<page>.rs`              | One page. Turn it into a folder when it grows.                  |
| `src/components/<name>/`            | `mod.rs`, `component.rs`, `config.rs`, and `skeleton.rs` if any |
| `src/client/`                       | Requests, the live snapshot, pages' data, the accounts in view  |
| `src/stores/`                       | State the whole app shares                                      |
| `src/dom/`                          | Listeners, timers, focus, portals, ids, attribute values        |
| `src/view.rs`, `src/signals.rs`     | `Slot`, `keyed`, `renewed`, `shown`; `set_if_new`, `AsyncCallback` |
| `src/router/`                       | `Route`, `Link`, `Search`, `use_router`                         |
| `src/virtual_list/`                 | Windowed lists                                                  |

Logic without a browser goes in `oi-core`, or in a module of its own with native tests, such as
`virtual_list/layout.rs`.

## Patterns

**Classes.** Literals live in `config.rs`. `cn!` from `oi-core` joins them, skips `None` and lets
the last conflicting class win. Without a condition or a caller's class, use the constant itself.

```rust
class=move || cn!(ROW_CLASS, checked.get().then_some(ROW_CHECKED_CLASS), class.get())
```

**Props.** Take `#[prop(into)] Signal<T>` for what can change, plain values for what cannot and
`#[prop(into)] Callback<T>` for events. A native event or an extra attribute goes on the component
as on an element: `<Button on:click=save attr:aria-label="Save">`. View content in a prop or a
struct is a `Slot`.

**Derive, then act.** What follows from other state is a `Memo` or a closure in the view. What
follows from a user's action belongs in its handler. An `Effect` only syncs with a browser API.
Writes that may change nothing go through `set_if_new`, because `set` always notifies.

**Global stores.** A store is a `static` that loads itself from `localStorage`, with the key and
format of the TypeScript. Implement `Persisted` for the type and write changes through a function.
State that is not persisted is a `static LazyLock<ArcRwSignal<T>>`.

```rust
let currency = move || SETTINGS.with(|settings| settings.currency);
update_settings(|settings| settings.currency = Currency::Eur); // stores it, applies the theme
```

**The shell.** `AppShell` draws the page inside `AccountGate`, which mounts it anew when the account
in view changes. A page therefore starts clean for each account and never sees one that is not
connected. Call `restore_focus_to_heading` when a control goes away with nothing nearer to take its
focus, and `focus_transfer_status` when a transfer replaces the control that started it.
`open_add_account` and `open_reauth` open the one sign-in dialog from anywhere. Links preload
nothing: the TypeScript did it for its code-split pages, and here all pages are in one bundle.

**Panics.** A panic in WebAssembly cannot be caught. `install_panic_screen` puts `RootError` in
place of the app, as React's error boundary did for a render that threw.

**Context.** For what one part of the tree shares. Wrap the value in a type of its own, since the
type is the key.

```rust
provide_context(router);                 // in provide_router
let router: Router = expect_context();   // in use_router
```

**Search parameters.** `Search` reads and writes them as TanStack Router did, so `?q=123` is a
number and not text. Parameters the page does not know are kept.

```rust
let query = move || router.search().read().text(QUERY_KEY).unwrap_or_default().to_owned();
let next = router.search().get_untracked().with(QUERY_KEY, &text);
router.navigate(Route::Items, next, HistoryMode::Replace);
```

**Listeners, timers, observers.** Each is a guard that stops when dropped. `until_cleanup` keeps it
until the component unmounts or the effect runs again. Keep it in a `StoredValue::new_local` when
you must stop it earlier. Listeners on an element of your own view are plain `on:event`.

```rust
listen(&window(), "resize", Phase::Bubble, move |_: Event| close()).until_cleanup();
let timer = StoredValue::new_local(None);
timer.set_value(Some(timeout(DELAY, move || open.set(true)))); // replaces the one before
```

**Focus.** Call `focus` in the handler. An element that the same handler causes to appear does not
exist yet, so wait for it. `restore_lost_focus` returns focus after a dialog or a removed row.

```rust
after_render(move || if let Some(input) = input.get_untracked() { focus(&input) });
```

**Portals.** `<BodyPortal>` puts its children at the end of `<body>` without a wrapper. Leptos' own
`Portal` adds a `div`.

**Controlled inputs.** Bind the property and hand the event to a helper, which puts back a value
the handler refused, as React does.

```rust
<input prop:value=text on:input=controlled_input(text, on_change) />
<input type="checkbox" prop:checked=checked on:change=controlled_checkbox(checked, on_change) />
```

**Attributes.** A `bool` attribute is present or absent, right for `disabled` and wrong for ARIA:
use `aria-expanded=move || aria(open.get())`. `None` leaves an attribute out. Numbers go through
`number`, `px` or `percent`, which print as JavaScript does. Ids come from `use_id()`.

**A `key` that starts something over.** `{move || view(key.get())}` keeps the elements when the
type of the view is the same. Use `renewed(key, |key| ...)` where React gives one element a `key`.

**Depending on a memo.** In an effect that only has to notice a change, call `depend_on(&memo)`, not
`memo.track()`. A memo nobody has read has never run, so tracking it alone never wakes the effect.

**Handlers that run while an element is removed.** Removing a focused element fires `focusout`
after its signals are gone. Read signals and run callbacks there with the `try_` forms: a panic
ends the app.

**Lists.** `keyed` keeps a row's element while its key is there, and gives the row its item as a
signal. Use it wherever rows change. A fixed list is `collect_view()`.

```rust
{keyed(items, |_, item| item.id.clone(), |item| view! { <li>{move || item.read().name.clone()}</li> })}
```

**No extra nodes.** Return several roots or `Option<View>` instead of a wrapper `div`. Leptos
leaves empty comments where content can change. They do not affect layout or CSS selectors, but
`firstChild` can be one, so use `first_element_child`.

**Long lists.** `use_virtualizer(container, count, estimate, spacing)` mounts the rows near the
view. It covers what the app used of `@tanstack/react-virtual`: a scrolling element, overscan, gap,
padding, measured rows and scrolling to an index. It has no window scrolling, scroll margin or
lanes, which nothing used.

**Icons.** `<Icon icon=&icons::STAR size=12 />` renders what lucide-react does. For a new one, add
its import to the React app's list and run `node crates/web/tools/generate-icons.mjs`.

## Loading data

`src/client` is `storage.client.ts` and the account hooks. Everything it returns is a signal.

```rust
let storage = use_storage_snapshot();                      // the account(s) in view, live
let revision = Memo::new(move |_| storage.read().revision);
let prices = Signal::derive(|| SETTINGS.with(Settings::price_query));
let path = use_scoped_path(Signal::derive(move || format!("{}?{}", storage_api::ITEMS, prices.get())));
let data: Remote<InventoryResponse> = use_remote_data(path, revision);
use_restore_focus_on_recovery(data.status());

move || match data.status().get() {
    RemoteStatus::Loading => view! { <ItemTableSkeleton /> }.into_any(),
    RemoteStatus::Error => view! {
        <LoadError message=data.message() on_retry=data.retry() retrying=data.retrying() />
    }.into_any(),
    RemoteStatus::Ready => view! { <Items response=data.ready() /> }.into_any(),
}
```

- Choose the view by `status()` and pass signals into it. A `match` on `data()` would rebuild the
  whole page for every refetch and drop the focused Retry button.
- `ready()` holds an `Arc`, so cloning it is free. Two responses are equal only when they are the
  same one: a refetch that says the same still notifies.
- `use_remote_data_with(path, revision, PreviousPath::Discard)` is `keepPreviousPath: false`.
- Read a path as one type everywhere, because pages share the cache.
- `use_app_snapshot()` changes with every push. Take the part you need through a `Memo`.

`post_json(path, &body)` and `post_for_json` are the mutations. Their error turns into the text to
show, so `?` works in a handler that returns an `Outcome`. A request with timing of its own, such as
a search, uses `get_json` with the signal of an `Abort`, which cancels when dropped.

**Faking the API.** `FakeApi::install()` replaces `fetch` and `EventSource` until it is dropped,
and forgets what earlier tests loaded, picked and set. Install it before you mount.

```rust
let api = FakeApi::install();
api.respond(storage_api::ITEMS, |_| Reply::json(json!({ "items": [item()], .. })));
let host = mount_at("/items", || view! { <ItemsPage /> }).await;
api.push(&app_snapshot([account_state(STEAM_ID_A)])).await;   // down the live stream
until(|| exists(&host, "[role=rowgroup]")).await;
assert_eq!(api.calls_to(storage_api::ITEMS).len(), 1);
```

`Reply::status`, `Reply::text` and `Reply::offline` are the ways to fail. `reply.after(&gate)` holds
an answer until `gate.open().await`, which is how to test what happens in between. The data of
`test/fixtures.ts` is in `support/fixtures.rs`.

## Comparing with React

`tools/goldens/dom.tsx` renders the React components and records their HTML in
`fixtures/golden/dom/`. Add a case to a `*.cases.tsx` file, then run this in the repository root:

```sh
TZ=Etc/GMT-10 node --import ./test/setup/register.ts crates/web/tools/goldens/dom.tsx
```

The Rust test mounts the same case and calls `Golden::new(GOLDEN).assert("case name", &host)`. It
compares tags, order, text, attributes and parsed styles. It ignores comments, the order of
attributes (the `view!` macro writes `class` and `style` first) and the numbers in generated ids.

A page is a case too. `served(page(Route, "/path"), replies)` in `tools/goldens/page.tsx` renders it
against samples from `pages.samples.json`, and `server` and `open_page` in `tests/browser/pages.rs`
do the same for Rust. Use `becomes` in place of `assert` there, as it waits for the page to settle.
Mount cases with images after `OutOfSight::new()`: the recorded images are still loading, and in a
real browser they would have failed by then.

Behaviour tests use `tests/browser/support`: `mount`, `find`, `click`, `press` and `settle`. If
every test that waits for a frame, a resize or a dialog's `close` event fails at once, your
headless Chrome is not drawing. It happens while the display sleeps.
