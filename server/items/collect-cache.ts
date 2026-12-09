import type { StorageGateway } from "../steam/steam.types.ts";
import { COLLECT_CACHE } from "./collect-cache.config.ts";
import type {
  BodyEntry,
  CollectEntry,
  CollectInputs,
  CollectRequest,
} from "./collect-cache.types.ts";
import { collectItems, type CollectedItem } from "./collect.ts";

/** Stores `value` as the most recently used and drops the oldest beyond `max`. */
function remember<V>(map: Map<string, V>, key: string, value: V, max: number): void {
  map.delete(key);
  map.set(key, value);
  for (const oldest of map.keys()) {
    if (map.size <= max) return;
    map.delete(oldest);
  }
}

function readInputs(
  gateway: StorageGateway,
  { catalog, book, loadNotes }: CollectRequest,
): CollectInputs {
  const units = gateway.getUnits();
  return {
    gateway,
    catalog,
    book,
    revision: gateway.getSnapshot().revision,
    raws: gateway.getInventory().concat(...units.map((unit) => unit.items)),
    units: units.map(({ id, name, items }) => ({ id, name, size: items.length })),
    notes: loadNotes(gateway.getSteamId()),
  };
}

/**
 * The revision alone is not enough: a new Game Coordinator session replaces the
 * inventory without any item event, so the items themselves are compared too.
 */
function unchanged(entry: CollectEntry, now: CollectInputs): boolean {
  return (
    entry.gateway === now.gateway &&
    entry.catalog === now.catalog &&
    entry.book === now.book &&
    entry.revision === now.revision &&
    entry.raws.length === now.raws.length &&
    entry.raws.every((raw, i) => raw === now.raws[i]) &&
    entry.units.length === now.units.length &&
    entry.units.every((unit, i) => {
      const other = now.units[i];
      return unit.id === other?.id && unit.name === other.name && unit.size === other.size;
    }) &&
    entry.notes.size === now.notes.size &&
    [...entry.notes].every(([id, note]) => now.notes.get(id) === note)
  );
}

function firstExpiry(items: readonly CollectedItem[]): number {
  return items.reduce(
    (first, { view }) => Math.min(first, view.tradableAfter ?? Infinity),
    Infinity,
  );
}

/**
 * Remembers decoded, priced items per account so a request only decodes them again
 * when something they depend on has changed. Returned lists are shared between
 * requests and must not be modified.
 */
export function createCollectCache() {
  const entries = new Map<string, CollectEntry>();
  const bodies = new Map<string, BodyEntry>();

  function collect(gateway: StorageGateway, request: CollectRequest): readonly CollectedItem[] {
    const key = `${gateway.getSteamId()} ${request.scope}`;
    const inputs = readInputs(gateway, request);
    const now = Date.now();
    let entry = entries.get(key);
    if (!entry || now < entry.builtAt || now >= entry.expiresAt || !unchanged(entry, inputs)) {
      const items = collectItems(gateway, inputs.catalog, inputs.book, inputs.notes);
      entry = {
        ...inputs,
        // Copied so a caller that reuses its map cannot change what was compared.
        notes: new Map(inputs.notes),
        items,
        builtAt: now,
        expiresAt: firstExpiry(items),
      };
    }
    remember(entries, key, entry, COLLECT_CACHE.maxEntries);
    return entry.items;
  }

  return {
    collect,
    /** Items of several accounts, in account order. */
    collectAll: (gateways: readonly StorageGateway[], request: CollectRequest): CollectedItem[] =>
      gateways.flatMap((gateway) => collect(gateway, request)),
    /** The `/api/items` response body, serialised once for as long as the items stay the same. */
    itemsBody(
      gateways: readonly StorageGateway[],
      request: CollectRequest,
      currency: string,
    ): Buffer {
      const parts = gateways.map((gateway) => collect(gateway, request));
      const priceUpdatedAt = request.book.fetchedAt;
      const key = [request.scope, ...gateways.map((gateway) => gateway.getSteamId())].join(" ");
      let entry = bodies.get(key);
      if (
        !entry ||
        entry.currency !== currency ||
        entry.priceUpdatedAt !== priceUpdatedAt ||
        !entry.parts.every((part, i) => part === parts[i])
      ) {
        const items = parts.flatMap((part) => part.map((c) => c.view));
        const body = Buffer.from(JSON.stringify({ items, currency, priceUpdatedAt }));
        entry = { parts, currency, priceUpdatedAt, body };
      }
      remember(bodies, key, entry, COLLECT_CACHE.maxBodies);
      return entry.body;
    },
  };
}
