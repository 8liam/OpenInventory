# Performance

Measure before and after a change that is meant to make something faster, on the same machine. This prints how long
sorting, filtering and drawing a frame take with 5000 and 20000 items, how long the pages take to open, and how long the
dashboard takes to draw with up to two years of value history:

```sh
CARGO_PROFILE_DEV_OPT_LEVEL=3 cargo run -p oi-ui --features fixture --example pictures -- --measure
```

It runs on the made-up accounts and draws without a screen, so it says nothing about the graphics card. The made-up
accounts do not build with `--release`, hence the variable.

[docs/rust/desktop.md](../rust/desktop.md#release-profile) has the size, the start time and the opening of Storage for each
release profile. [docs/rust/ui.md](../rust/ui.md#tables-and-long-lists) says what keeps the long lists fast.

The audit of the Electron app, with its own benchmark, is in `docs/perf/desktop-audit.md` at commit `0e82d69`. Its
figures were taken in another way and cannot be compared with these.
