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
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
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
| `src/stores/`                       | State the whole app shares                                      |
| `src/dom/`                          | Listeners, timers, focus, portals, ids, attribute values        |
| `src/view.rs`, `src/signals.rs`     | `Slot`, `keyed`, `shown`; `set_if_new`, `AsyncCallback`         |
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

## Comparing with React

`tools/goldens/dom.tsx` renders the React components and records their HTML in
`fixtures/golden/dom/`. Add a case to a `*.cases.tsx` file, then run this in the repository root:

```sh
node --import ./test/setup/register.ts crates/web/tools/goldens/dom.tsx
```

The Rust test mounts the same case and calls `Golden::new(GOLDEN).assert("case name", &host)`. It
compares tags, order, text, attributes and parsed styles. It ignores comments, the order of
attributes (the `view!` macro writes `class` and `style` first) and the numbers in generated ids.

Behaviour tests use `tests/browser/support`: `mount`, `find`, `click`, `press` and `settle`. If
every test that waits for a frame, a resize or a dialog's `close` event fails at once, your
headless Chrome is not drawing. It happens while the display sleeps.
