/** Stands in for `server/steam/steam.real.ts` in the benchmark bundle. It never talks to Steam. */
import {
  AUTH_STATUS,
  GC_ATTRIBUTE,
  ITEM_DATA,
  ITEM_DEF,
} from "../../src/lib/storage/storage.config.ts";
import type { StorageSnapshot } from "../../src/lib/storage/storage.types.ts";
import type { Database } from "../../server/db/db.types.ts";
import type { GcItem, StorageGateway, UnitContents } from "../../server/steam/steam.types.ts";
import type { SavedSession } from "../../server/steam/session-file.ts";
import type { SessionStore } from "../../server/steam/session-store.ts";
import { PERF } from "./perf.config.ts";

type Record_ = {
  readonly def_index?: string | number;
  readonly paint_index?: string | number;
  readonly weapon?: { readonly weapon_id: number };
  readonly min_float?: number;
  readonly max_float?: number;
  readonly stattrak?: boolean;
};

const SHARE = { skin: 0.55, crate: 0.15, sticker: 0.2 } as const;
const STICKERED = 0.4;
const MAX_STICKERS = 4;
const FIRST_ITEM_ID = 10_000_000_000;

function randomFrom(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 48271) % 2147483647;
    return state / 2147483647;
  };
}

function load(db: Database, name: string): Record_[] {
  const raw = db.getCacheStale(`${ITEM_DATA.cachePrefix}${name}`);
  if (!raw) throw new Error(`Seed the item catalog first: ${name} is missing`);
  return JSON.parse(raw) as Record_[];
}

function generate(db: Database, total: number): GcItem[] {
  const random = randomFrom(PERF.randomSeed);
  const skins = load(db, "skins_not_grouped").filter(
    (s) => s.weapon && s.paint_index !== undefined,
  );
  const crates = load(db, "crates").filter((c) => c.def_index !== undefined);
  const stickers = load(db, "stickers").filter((s) => s.def_index !== undefined);
  const agents = load(db, "agents").filter((a) => a.def_index !== undefined);
  const pick = <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)] as T;
  const stickerId = () => Number(pick(stickers).def_index);

  return Array.from({ length: total }, (_, index): GcItem => {
    const id = String(FIRST_ITEM_ID + index);
    const roll = random();
    if (roll < SHARE.skin) {
      const skin = pick(skins);
      const min = skin.min_float ?? 0;
      const count = random() < STICKERED ? 1 + Math.floor(random() * MAX_STICKERS) : 0;
      return {
        id,
        def_index: skin.weapon?.weapon_id ?? 0,
        paint_index: Number(skin.paint_index),
        paint_wear: min + random() * ((skin.max_float ?? 1) - min),
        paint_seed: Math.floor(random() * 1000),
        ...(skin.stattrak
          ? { attribute: [{ def_index: GC_ATTRIBUTE.killEater, value_bytes: Buffer.alloc(4) }] }
          : {}),
        stickers: Array.from({ length: count }, (_, slot) => ({ sticker_id: stickerId(), slot })),
      };
    }
    if (roll < SHARE.skin + SHARE.crate) return { id, def_index: Number(pick(crates).def_index) };
    if (roll < SHARE.skin + SHARE.crate + SHARE.sticker)
      return { id, def_index: ITEM_DEF.sticker, stickers: [{ sticker_id: stickerId(), slot: 0 }] };
    return { id, def_index: Number(pick(agents).def_index) };
  });
}

export function createRealGateway(
  db: Database,
  _sessions: SessionStore,
  _nameOf: (raw: GcItem) => string,
  session: SavedSession,
): StorageGateway {
  const { inventoryItems, unitCount, itemsPerUnit } = PERF;
  const items = generate(db, inventoryItems + unitCount * itemsPerUnit);
  const inventory = items.slice(0, inventoryItems);
  const units: UnitContents[] = Array.from({ length: unitCount }, (_, index) => {
    const from = inventoryItems + index * itemsPerUnit;
    return {
      id: String(index + 1),
      name: `Unit ${index + 1}`,
      items: items.slice(from, from + itemsPerUnit),
    };
  });
  const snapshot: StorageSnapshot = {
    auth: { status: AUTH_STATUS.ready, displayName: "Bench" },
    units: units.map((u) => ({ id: u.id, name: u.name, itemCount: u.items.length, loaded: true })),
    loadingUnits: false,
    transfer: { status: "idle" },
    syncError: null,
    revision: 1,
  };
  const unsupported = () => Promise.reject(new Error("Not available in the benchmark"));
  return {
    getSnapshot: () => snapshot,
    subscribe: () => () => undefined,
    notifyChanged: () => undefined,
    ensureConnected: () => undefined,
    reconnect: () => undefined,
    disconnect: () => undefined,
    logout: () => undefined,
    getInventory: () => inventory,
    getUnits: () => units,
    refreshUnits: () => Promise.resolve(),
    transferItems: () => undefined,
    transferPlan: () => undefined,
    renameUnit: unsupported,
    activateTerminal: unsupported,
    requestNextOffer: unsupported,
    getTerminalOffer: unsupported,
    cancelTransfer: () => undefined,
    dismissTransfer: () => undefined,
    onReady: () => undefined,
    getSteamId: () => session.steamId,
    getWebCookies: unsupported,
  };
}
