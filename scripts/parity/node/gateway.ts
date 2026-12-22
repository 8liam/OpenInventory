/**
 * Stands in for `server/steam/steam.real.ts`. Its rules are written down in
 * docs/rust/architecture.md, because the Rust fake gateway has to follow the same ones:
 * every change bumps the snapshot revision by exactly one and tells the listeners once.
 */
import {
  AUTH_STATUS,
  FINAL_OFFER_POINTS,
  GC_ATTRIBUTE,
  STORAGE_LIMITS,
} from "../../../src/lib/storage/storage.config.ts";
import { INVENTORY_LOCATION_ID } from "../../../src/lib/items/item.types.ts";
import type {
  StorageSnapshot,
  TransferRequest,
  TransferState,
} from "../../../src/lib/storage/storage.types.ts";
import type { Database } from "../../../server/db/db.types.ts";
import type { SavedSession } from "../../../server/steam/session-file.ts";
import type { SessionStore } from "../../../server/steam/session-store.ts";
import {
  UserFacingError,
  type GcItem,
  type SnapshotListener,
  type StorageGateway,
  type UnitContents,
} from "../../../server/steam/steam.types.ts";
import type { FixtureItem } from "../fixture-items.ts";
import { gatewayFile, scenario } from "./scenario.ts";

const STATUS = { badRequest: 400, notFound: 404, conflict: 409 } as const;
/** An activated Terminal runs for this long from the frozen clock. */
const ACTIVATED_SECONDS = 7 * 24 * 60 * 60;

function revive(raw: FixtureItem): GcItem {
  const { attribute, tradable_after, ...rest } = raw;
  return {
    ...rest,
    ...(tradable_after === undefined ? {} : { tradable_after: new Date(tradable_after) }),
    ...(attribute === undefined
      ? {}
      : {
          attribute: attribute.map(({ def_index, value_bytes }) => ({
            def_index,
            value_bytes: Buffer.from(value_bytes.data),
          })),
        }),
  };
}

function withAttribute(item: GcItem, def_index: number, value: number): GcItem {
  const value_bytes = Buffer.alloc(4);
  value_bytes.writeUInt32LE(value);
  const others = (item.attribute ?? []).filter((entry) => entry.def_index !== def_index);
  return { ...item, attribute: [...others, { def_index, value_bytes }] };
}

export function createRealGateway(
  _db: Database,
  sessions: SessionStore,
  _nameOf: (raw: GcItem) => string,
  { steamId }: SavedSession,
): StorageGateway {
  const setup = scenario.accounts.find((account) => account.steamId === steamId) ?? { steamId };
  const fixture = gatewayFile[steamId];
  if (!fixture) throw new Error(`No fixture account ${steamId}`);
  let inventory: readonly GcItem[] = setup.empty ? [] : fixture.inventory.map(revive);
  const units = setup.empty ? [] : fixture.units;
  const unitNames = new Map(units.map((unit) => [unit.id, unit.name]));
  const contents: readonly UnitContents[] = units
    .filter((unit) => !setup.unloadedUnits?.includes(unit.id))
    .map((unit) => ({ id: unit.id, name: unit.name, items: unit.items.map(revive) }));
  const offerIndex = new Map<string, number>();
  const listeners = new Set<SnapshotListener>();
  const readyListeners: ((id: string) => void)[] = [];
  let revision = 1;
  let connected = false;
  let auth: StorageSnapshot["auth"] = { status: AUTH_STATUS.idle };
  let transfer: TransferState = { status: "idle" };

  const isReady = () => auth.status === AUTH_STATUS.ready;
  const connectedAuth = (setup.snapshot?.auth ?? {
    status: AUTH_STATUS.ready,
    displayName: fixture.session.displayName,
  }) as StorageSnapshot["auth"];

  function getSnapshot(): StorageSnapshot {
    return {
      auth,
      units: isReady()
        ? units.map((unit) => ({
            id: unit.id,
            name: unitNames.get(unit.id) ?? unit.name,
            itemCount: unit.itemCount,
            loaded: contents.some((loaded) => loaded.id === unit.id),
          }))
        : [],
      loadingUnits: isReady() && (setup.snapshot?.loadingUnits ?? false),
      transfer,
      syncError: isReady() ? (setup.snapshot?.syncError ?? null) : null,
      revision,
    };
  }
  function changed(): void {
    revision += 1;
    const snapshot = getSnapshot();
    for (const listener of listeners) listener(snapshot);
  }
  function applyConnected(): void {
    connected = true;
    auth = connectedAuth;
    transfer = (setup.snapshot?.transfer as TransferState | undefined) ?? { status: "idle" };
  }
  if (!setup.lazy) applyConnected();

  const placeName = (id: string) =>
    id === INVENTORY_LOCATION_ID ? "Inventory" : unitNames.get(id);
  /** The checks of `prepareTransfer` in steam.real.ts, in its order and with its messages. */
  function check({ from, to, ...step }: Pick<TransferRequest, "from" | "to" | "itemIds">) {
    if (transfer.status === "running")
      throw new UserFacingError("A transfer is already running", STATUS.conflict);
    const itemIds = [...new Set(step.itemIds)];
    if (itemIds.length === 0 || itemIds.length > STORAGE_LIMITS.maxItemsPerTransfer)
      throw new UserFacingError(
        `Select between 1 and ${STORAGE_LIMITS.maxItemsPerTransfer} items`,
        STATUS.badRequest,
      );
    if (from === to)
      throw new UserFacingError("Source and destination are the same", STATUS.badRequest);
    const fromName = placeName(from);
    const toName = placeName(to);
    if (!fromName || !toName) throw new UserFacingError("Storage unit not found", STATUS.notFound);
    const source =
      from === INVENTORY_LOCATION_ID ? inventory : contents.find((unit) => unit.id === from)?.items;
    if (!source)
      throw new UserFacingError("That storage unit hasn't finished loading yet", STATUS.conflict);
    if (!itemIds.every((id) => source.some((item) => item.id === id)))
      throw new UserFacingError(
        "Some of those items are no longer in the source. Refresh and try again.",
        STATUS.conflict,
      );
    const room =
      STORAGE_LIMITS.unitCapacity - (units.find((unit) => unit.id === to)?.itemCount ?? 0);
    if (itemIds.length > room)
      throw new UserFacingError(`${toName} can hold ${room} more items`, STATUS.badRequest);
    return { fromName, toName, count: itemIds.length };
  }
  function currentOffer(terminalId: string): readonly GcItem[] {
    const offers = fixture?.offers[terminalId];
    return offers?.[offerIndex.get(terminalId) ?? 0]?.items.map(revive) ?? [];
  }
  function replaceItem(id: string, change: (item: GcItem) => GcItem): void {
    inventory = inventory.map((item) => (item.id === id ? change(item) : item));
  }

  return {
    getSnapshot,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    notifyChanged: changed,
    ensureConnected() {
      if (connected) return;
      applyConnected();
      changed();
      for (const listener of readyListeners) listener(steamId);
    },
    reconnect() {
      if (setup.reconnectError) throw new UserFacingError(setup.reconnectError, STATUS.conflict);
      applyConnected();
      changed();
    },
    disconnect() {
      auth = { status: AUTH_STATUS.signedOut };
      changed();
    },
    logout() {
      auth = { status: AUTH_STATUS.signedOut };
      sessions.forAccount(steamId).clear();
      changed();
    },
    getInventory: () => (isReady() ? inventory : []),
    getUnits: () =>
      isReady()
        ? contents.map((unit) => ({ ...unit, name: unitNames.get(unit.id) ?? unit.name }))
        : [],
    refreshUnits: async () => changed(),
    transferItems(request) {
      const { fromName, toName, count: total } = check(request);
      transfer = { status: "running", total, done: 0, fromName, toName, plan: null };
      changed();
    },
    transferPlan({ steps }) {
      const [first] = steps;
      if (!first) throw new Error("The server lets no empty plan through");
      const { fromName, toName } = check(first);
      const total = steps.reduce((sum, step) => sum + new Set(step.itemIds).size, 0);
      const plan = { step: 1, steps: steps.length };
      transfer = { status: "running", total, done: 0, fromName, toName, plan };
      changed();
    },
    async renameUnit(unitId, name) {
      if (!unitNames.has(unitId))
        throw new UserFacingError("Storage unit not found", STATUS.notFound);
      unitNames.set(unitId, name);
      changed();
    },
    async activateTerminal(terminalId) {
      const expiry = Math.floor(Date.now() / 1000) + ACTIVATED_SECONDS;
      replaceItem(terminalId, (item) => withAttribute(item, GC_ATTRIBUTE.expirationDate, expiry));
      changed();
    },
    getTerminalOffer: async (terminalId) => currentOffer(terminalId),
    async requestNextOffer(terminalId) {
      if (!fixture.offers[terminalId])
        throw new UserFacingError("This Terminal has no offer yet", STATUS.conflict);
      const next = (offerIndex.get(terminalId) ?? 0) + 1;
      const offer = fixture.offers[terminalId]?.[next];
      if (!offer) throw new UserFacingError("This is the final offer", STATUS.conflict);
      offerIndex.set(terminalId, next);
      const points = Math.min(offer.points, FINAL_OFFER_POINTS);
      replaceItem(terminalId, (item) =>
        withAttribute(item, GC_ATTRIBUTE.questPointsRemaining, points),
      );
      changed();
      return currentOffer(terminalId);
    },
    cancelTransfer() {
      if (transfer.status !== "running") return;
      transfer = { ...transfer, status: "finished", cancelled: true, failures: [] };
      changed();
    },
    dismissTransfer() {
      if (transfer.status !== "finished") return;
      transfer = { status: "idle" };
      changed();
    },
    onReady: (listener) => void readyListeners.push(listener),
    getSteamId: () => steamId,
    getWebCookies: () => Promise.reject(new Error("Steam Community is not in the fixture")),
  };
}
