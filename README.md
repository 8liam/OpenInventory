<p align="center">
  <img src="docs/logo.svg" alt="OpenInventory logo" width="120" height="120" />
</p>

<h1 align="center">OpenInventory</h1>

<p align="center">A desktop app for your CS2 inventory and storage units, for <b>macOS</b>, <b>Windows</b> and <b>Linux</b>.</p>

<p align="center">
  <a href="https://github.com/8liam/OpenInventory/releases/latest"><b>Download the latest release</b></a>
</p>

<table>
  <tr>
    <td align="center"><a href="docs/dashboard.png"><img src="docs/dashboard.png" alt="Dashboard" width="280" /></a><br /><sub>Dashboard</sub></td>
    <td align="center"><a href="docs/items.png"><img src="docs/items.png" alt="Items" width="280" /></a><br /><sub>Items</sub></td>
    <td align="center"><a href="docs/storage-units.png"><img src="docs/storage-units.png" alt="Storage units" width="280" /></a><br /><sub>Storage units</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/cases.png"><img src="docs/cases.png" alt="Case openings" width="280" /></a><br /><sub>Case openings</sub></td>
    <td align="center"><a href="docs/tradeup.png"><img src="docs/tradeup.png" alt="Trade-up" width="280" /></a><br /><sub>Trade-up</sub></td>
  </tr>
</table>

The pictures are from version 0.11.0, the last one made with Electron.

Sign in with the Steam mobile app (as many accounts as you like) and OpenInventory shows what you own, where it is and what it's worth, with history that builds up over time. Everything is cached in a local SQLite file on your own machine.

## Features

- **Dashboard**: total value with 24h/7d/30d change, value history, breakdowns by type, rarity, wear and location, top holdings, lowest and highest floats.
- **Items**: everything across your inventory and storage units, searchable and filterable, with floats, stickers, charms and prices.
- **Storage units**: all units load automatically and are cached for instant restarts.
- **Move items** between your inventory and storage units, confirmed by the Game Coordinator with live progress.
- **Cases**: opening stats from your Steam inventory history: rarity split, rarest pulls, gold drought.
- **Trade-up finder**: read-only EV estimates for ranked contracts. It can't perform trade-ups.
- **Terminals**: browse offers, and activate or skip to the next offer behind a confirmation (both are irreversible). It never buys anything.
- **Multiple accounts** with a combined "All accounts" view.
- **Exports** of item data and value history as CSV or JSON.

Apart from moving items, renaming storage units and the Terminal actions above, OpenInventory is read-only. It never lists or trades anything.

## Download

Get the package for your system from the [latest release](https://github.com/8liam/OpenInventory/releases/latest):

| System                                         | File        |
| ---------------------------------------------- | ----------- |
| macOS 13 or newer, Apple silicon or Intel      | `.dmg`      |
| Windows, x64                                   | `.exe`      |
| Linux, x64, with a graphics driver for Vulkan  | `.AppImage` |

**The packages are not signed**, so the system warns you at the first start:

- Windows: choose **More info**, then **Run anyway**.
- macOS: open the app once, then allow it in System Settings under **Privacy & Security**. Or run
  `xattr -cr /Applications/OpenInventory.app`.
- Linux: make the file executable with `chmod +x`.

On Windows and Linux the app updates itself. On macOS it tells you when there is a new version and opens the
download page. An update has to match the checksum in its release. There is no signature to check, so you trust
this repository and [the workflow](.github/workflows/release.yml) that builds the packages.

## Good to know

- **One session per account.** Steam allows one game session per account. If CS2 or another OpenInventory is signed in to the same account, they take the session from each other. OpenInventory never forces it: close the other one, then press **Reconnect**.
- **Protect your data.** Your Steam refresh token is stored per account in `sessions/<steamId>.json` in the data folder. On macOS and Linux only your user can read the file. Anyone who has it can act as your account until you remove the account in Settings.
- **Only on your machine.** The app runs its own small server on `127.0.0.1` while it is open. Every start has a new random password that only the app knows, and requests for another host name or from another website are refused.

The data folder is the one the Electron version used, so its accounts, history and settings are still there:

| System  | Folder                                                     |
| ------- | ---------------------------------------------------------- |
| macOS   | `~/Library/Application Support/openinventory/data`         |
| Windows | `%APPDATA%\openinventory\data`                             |
| Linux   | `~/.config/openinventory/data`, or under `$XDG_CONFIG_HOME` |

Set `OPENINVENTORY_DATA_DIR` to use another one.

## Develop

The app is written in Rust and draws with [GPUI](https://gpui.rs). [rustup](https://rustup.rs) installs the
version in `rust-toolchain.toml` by itself. On a Mac you also need Xcode, on Windows the C++ build tools of
Visual Studio, and on Ubuntu these packages:

```sh
sudo apt-get install libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev
```

```sh
cargo run -p oi-ui                          # the app, on your own data
OPENINVENTORY_DATA_DIR=$(mktemp -d) \
  cargo run -p oi-ui --features fixture -- --fixture fixtures/parity --scenario main   # made-up accounts
cargo test --workspace --features oi-steam/fixture,oi-server/fixture,oi-ui/fixture
```

| Folder           | What is in it                                                               |
| ---------------- | --------------------------------------------------------------------------- |
| `crates/core`    | Types and calculations                                                      |
| `crates/steam`   | The connection to Steam                                                     |
| `crates/server`  | The local server, with the database                                         |
| `crates/ui`      | The app, and what packs it                                                  |
| `data`           | [Rare patterns and notable stickers](data/README.md), which you can correct |
| `fixtures`       | [Recorded data](fixtures/README.md) for the tests                           |
| `site`           | The [landing page](https://openinventory.unsurf.sh) ([details](site/README.md)), with its own packages |

[docs/rust/architecture.md](docs/rust/architecture.md) is the place to start reading, and
[CONTRIBUTING.md](CONTRIBUTING.md) has the checks and how a release is made.

## Data sources

- Item names, rarities and images: [ByMykel/CSGO-API](https://github.com/ByMykel/CSGO-API) (images from Steam's CDN).
- Prices: [CSGOTrader](https://prices.csgotrader.app) marketplace feeds (Buff163 by default; Skinport, Steam, CSFloat, CS.MONEY, Youpin898 and LIS-SKINS selectable in Settings). Items with no listing count as zero.
- Value history is recorded hourly while OpenInventory runs, starting from your first sign-in; it can't be backfilled.

OpenInventory is not affiliated with or endorsed by Valve, Steam or Skinport.

## Credits

The Steam support builds on years of work by [Alex Corn (DoctorMcKay)](https://github.com/DoctorMcKay). See [CREDITS.md](CREDITS.md) for every library whose work this app builds on.

## License

[PolyForm Noncommercial 1.0.0](LICENSE): use, modify, fork and share for any noncommercial purpose. Source-available, not OSI open source. For commercial use, open an issue.
