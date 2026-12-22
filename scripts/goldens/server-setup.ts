/** The frozen clock, the fixture network and the fixture accounts the server recorders share. */
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { openDatabase } from "../../server/db/db.ts";
import type { Database } from "../../server/db/db.types.ts";
import type { GcItem, StorageGateway, UnitContents } from "../../server/steam/steam.types.ts";

/** Matches `CLOCK_MS` in fixtures/parity: 2026-11-18T09:30:00Z. */
export const NOW = 1_794_994_200_000;
/** Daylight saving, so a month or an hour worked out in the wrong zone shows. */
export const TIME_ZONE = "America/New_York";

const PARITY = new URL("../../fixtures/parity/", import.meta.url);
const FEED_HOST = "prices.csgotrader.app";

export type FixtureAccount = {
  readonly steamId: string;
  readonly inventory: readonly GcItem[];
  readonly units: readonly UnitContents[];
};
type RawAccount = Pick<FixtureAccount, "inventory" | "units">;

/** Feeds the tests swap in, by file name; everything else comes from fixtures/parity. */
export const feedOverrides = new Map<string, string>();

export function freeze(): void {
  process.env["TZ"] = TIME_ZONE;
  Date.now = () => NOW;
  globalThis.fetch = (input) => {
    const url = new URL(input instanceof Request ? input.url : input);
    const name = basename(url.pathname);
    const folder = url.host === FEED_HOST ? "feeds" : "catalog";
    const body = feedOverrides.get(name) ?? readFileSync(new URL(`${folder}/${name}`, PARITY));
    return Promise.resolve(new Response(body));
  };
}

export function temporaryDatabase(): Database {
  return openDatabase(mkdtempSync(join(tmpdir(), "openinventory-goldens-")));
}

/** Turns stored JSON back into what globaloffensive hands over. */
export function reviveItem(key: string, value: unknown): unknown {
  if (key === "tradable_after") return new Date(String(value));
  if (key === "value_bytes" && value !== null)
    return Buffer.from((value as { readonly data: number[] }).data);
  return value;
}

export function readFixture<T>(name: string): T {
  return JSON.parse(readFileSync(new URL(name, PARITY), "utf8"), reviveItem) as T;
}

export function fixtureAccounts(): FixtureAccount[] {
  const accounts = readFixture<Record<string, RawAccount>>("gateway.json");
  return Object.entries(accounts).map(([steamId, { inventory, units }]) => ({
    steamId,
    inventory,
    units,
  }));
}

/** The three gateway methods `collectItems` calls. */
export function gatewayOf(account: FixtureAccount): StorageGateway {
  return {
    getSteamId: () => account.steamId,
    getInventory: () => account.inventory,
    getUnits: () => account.units,
  } as StorageGateway;
}
