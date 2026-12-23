# Security policy

OpenInventory signs in to Steam with your account, so security reports are taken seriously.

## Reporting a vulnerability

Please **don't open a public issue**. Use [private vulnerability reporting](https://github.com/8liam/OpenInventory/security/advisories/new) on this repository. Expect an acknowledgement within a few days.

## Supported versions

Only the latest release receives fixes.

## What the app does with your account

- Your Steam refresh token is stored on your machine in `sessions/<steamId>.json` in the data folder (mode `0600` on macOS and Linux) and deleted when you remove the account.
- OpenInventory never lists or trades items; it reads your inventory, moves items between your inventory and storage units (each move confirmed by the Game Coordinator), renames storage units, and can activate a sealed Terminal. Activation is irreversible, so it is only sent after an explicit confirmation in the UI.
- No telemetry. Network access is limited to Steam, public item/price data and update checks against GitHub Releases.
- The app runs a server on `127.0.0.1` for its own window, on a port that changes. Each start makes a new random password that only the app knows. Requests for another host name, and changes that come from another website, are refused.
- The packages are not signed. An update is checked against the sha512 in its release, which does not help against somebody who can publish releases here.
