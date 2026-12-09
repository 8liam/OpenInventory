import {
  FINAL_OFFER_POINTS,
  GC_ATTRIBUTE,
  IMAGE_SIZE_SUFFIX,
  ITEM_DATA,
  ITEM_DEF,
  SOUVENIR_QUALITY,
  STEAM_ECONOMY_IMAGE_MARKER,
  WEAR_BANDS,
  WORST_WEAR_BAND,
} from "../../src/lib/storage/storage.config.ts";
import type { CharmView, StickerView, TerminalView } from "../../src/lib/items/item.types.ts";
import type { GcItem } from "../steam/steam.types.ts";
import {
  CACHE_REWRITE_DELAY_MS,
  CATALOG_FIELDS,
  CATALOG_FIELDS_KEY_PREFIX,
  CATALOG_FIELDS_SIGNATURE,
} from "./catalog.config.ts";
import { isSlim, project, toAsciiJson } from "./catalog-project.ts";
import type {
  Catalog,
  CatalogCache,
  CollectionRecord,
  CrateRecord,
  DescribedItem,
  GraffitiRecord,
  NamedRecord,
  SkinRecord,
  SpecialRecord,
} from "./catalog.types.ts";

const UNKNOWN_CATEGORY = "Other";
const NO_WEAR = "Not Painted";
const NAME_PREFIX = {
  slab: "Sticker Slab | ",
  sticker: "Sticker | ",
  souvenirCharm: "Souvenir Charm | ",
  souvenirPackage: "Souvenir Package",
  /** Vanilla knives and gloves are listed with a star; the base-weapon data omits it. */
  star: "★ ",
} as const;
const SOUVENIR_CHARM_CATEGORY = "Souvenir Charm";
const TERMINAL = { marker: "Terminal", sealed: "Sealed ", active: "Active " } as const;
const VANILLA_SKIN = "Vanilla";
const DEFAULT_MIN_FLOAT = 0;
const DEFAULT_MAX_FLOAT = 1;
const STARRED_CATEGORIES: readonly string[] = ["Knives", "Gloves"];

/** Appends to the list under `key`, creating it on first use. */
function addTo<K, V>(map: Map<K, V[]>, key: K, value: V): void {
  const list = map.get(key);
  if (list) list.push(value);
  else map.set(key, [value]);
}

/** The rewrite only saves space and time, so a locked or full database must not take the server down. */
function rewrite<T>(name: string, rows: T[], write: (json: string) => void): void {
  try {
    write(toAsciiJson(rows));
  } catch (error) {
    console.warn(`[catalog] ${name} cache could not be rewritten:`, error);
  }
}

/** Rewrites rows an older version cached with unread fields, once start-up is over. */
function rewriteLater<T>(name: string, rows: T[], write: (json: string) => void): void {
  setTimeout(() => rewrite(name, rows, write), CACHE_REWRITE_DELAY_MS).unref();
}

/** A corrupt (unparsable or non-array) cache row is treated as absent rather than allowed to crash startup. */
function parseCached<T>(
  name: string,
  raw: string | undefined,
  /** Given for rows read from the cache; rewrites them if they still hold unread fields. */
  write?: (json: string) => void,
): T[] | undefined {
  if (!raw) return undefined;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      // Fetched text is always projected; only rows this server cached can already be slim.
      const slim = write !== undefined && isSlim(parsed[0], CATALOG_FIELDS);
      const rows = (slim ? parsed : project(parsed, CATALOG_FIELDS)) as T[];
      if (write && !slim) rewriteLater(name, rows, write);
      return rows;
    }
    console.warn(`[catalog] ${name} cache is corrupt: expected an array`);
  } catch (error) {
    console.warn(`[catalog] ${name} cache is corrupt:`, error);
  }
  return undefined;
}

async function loadFile<T>(db: CatalogCache, name: string): Promise<T[]> {
  const key = `${ITEM_DATA.cachePrefix}${name}`;
  const fieldsKey = `${CATALOG_FIELDS_KEY_PREFIX}${name}`;
  const markCurrent = () => db.setCache(fieldsKey, CATALOG_FIELDS_SIGNATURE);
  const replace = (json: string) => {
    db.replaceCacheValue(key, json);
    markCurrent();
  };
  const cutWith = db.getCacheStale(fieldsKey);
  const current = cutWith === undefined || cutWith === CATALOG_FIELDS_SIGNATURE;
  const fresh = current
    ? parseCached<T>(name, db.getCache(key, ITEM_DATA.cacheTtlMs), replace)
    : undefined;
  if (fresh) return fresh;
  try {
    const response = await fetch(`${ITEM_DATA.baseUrl}/${name}.json`, {
      signal: AbortSignal.timeout(ITEM_DATA.fetchTimeoutMs),
    });
    if (!response.ok) throw new Error(`${name}.json returned ${response.status}`);
    const text = await response.text();
    // Validate before caching so a 200 with an HTML/non-array body can't overwrite good stale data.
    const rows = parseCached<T>(name, text);
    if (!rows) throw new Error(`${name}.json is not a JSON array`);
    db.setCache(key, toAsciiJson(rows));
    markCurrent();
    return rows;
  } catch (error) {
    console.warn(`[catalog] ${name} unavailable:`, error);
    const stale = db.getCacheStale(key); // stale data beats none
    return parseCached<T>(name, stale, replace) ?? [];
  }
}

export function sizedImage(url: string | undefined | null): string | null {
  if (!url) return null;
  return url.includes(STEAM_ECONOMY_IMAGE_MARKER) ? `${url}${IMAGE_SIZE_SUFFIX}` : url;
}

export function wearNameFor(float: number): string {
  return (WEAR_BANDS.find((band) => float < band.max) ?? WORST_WEAR_BAND).name;
}

function byDefIndex<T extends NamedRecord>(records: readonly T[]): Map<number, T> {
  const map = new Map<number, T>();
  for (const record of records)
    if (record.def_index !== undefined) map.set(Number(record.def_index), record);
  return map;
}

/** def_index -> category for non-skin items; earlier sources win, anything unlisted is a "Weapon". */
export function buildDefCategoryIndex(
  sources: readonly (readonly [string, readonly NamedRecord[]])[],
): Map<number, string> {
  const index = new Map<number, string>();
  for (const [category, records] of sources)
    for (const record of records) {
      if (record.def_index === undefined) continue;
      const defIndex = Number(record.def_index);
      if (!index.has(defIndex)) index.set(defIndex, category);
    }
  return index;
}

/** Element types of the GC item's lists; named so they hold up when a tool checks this file alone. */
type GcAttribute = NonNullable<GcItem["attribute"]>[number];
type GcSticker = NonNullable<GcItem["stickers"]>[number];

export function readUInt32(item: GcItem, attributeId: number): number | undefined {
  const bytes = item.attribute?.find((a: GcAttribute) => a.def_index === attributeId)?.value_bytes;
  return bytes && bytes.length >= 4 ? bytes.readUInt32LE(0) : undefined;
}

function hasAttribute(item: GcItem, attributeId: number): boolean {
  return item.attribute?.some((a: GcAttribute) => a.def_index === attributeId) ?? false;
}

/** What market listings read per hash name; the full record is not kept for this. */
type HashLook = Pick<NamedRecord, "image" | "rarity"> & { readonly category?: string };

function hashLook(record: NamedRecord, category: string | undefined): HashLook {
  return { image: record.image, rarity: record.rarity, category };
}

/**
 * Decodes raw GC items into names/images using public item data. Resolves in
 * the order paint -> kit -> charm -> music -> def_index, against ByMykel's
 * Steam-CDN-backed data.
 */
export async function loadCatalog(db: CatalogCache): Promise<Catalog> {
  const [
    skins,
    bases,
    crates,
    keys,
    tools,
    agents,
    collectibles,
    stickers,
    patches,
    graffiti,
    keychains,
    highlights,
    music,
    collections,
  ] = await Promise.all([
    loadFile<SkinRecord>(db, "skins_not_grouped"),
    loadFile<NamedRecord>(db, "base_weapons"),
    loadFile<CrateRecord>(db, "crates"),
    loadFile<NamedRecord>(db, "keys"),
    loadFile<NamedRecord>(db, "tools"),
    loadFile<NamedRecord>(db, "agents"),
    loadFile<NamedRecord>(db, "collectibles"),
    loadFile<NamedRecord>(db, "stickers"),
    loadFile<NamedRecord>(db, "patches"),
    loadFile<GraffitiRecord>(db, "graffiti"),
    loadFile<NamedRecord>(db, "keychains"),
    loadFile<NamedRecord>(db, "highlights"),
    loadFile<NamedRecord>(db, "music_kits"),
    loadFile<CollectionRecord>(db, "collections"),
  ]);

  // skins_not_grouped has no collection data; join it from collections.json by skin_id.
  const collectionsBySkin = new Map<string, string[]>();
  for (const collection of collections) {
    for (const entry of collection.contains) {
      addTo(collectionsBySkin, entry.id, collection.id);
    }
  }
  const collectionNameById = new Map(collections.map((c) => [c.id, c.name]));
  const collectionIdsOf = (skin: SkinRecord): readonly string[] =>
    (skin.skin_id ? collectionsBySkin.get(skin.skin_id) : undefined) ?? [];

  const skinByKey = new Map<string, SkinRecord>();
  const variantsBySkinId = new Map<string, SkinRecord[]>();
  /** Vanilla knives/gloves carry no rarity of their own; they share their category's skin tier. */
  const rarityByCategory = new Map<string, NonNullable<NamedRecord["rarity"]>>();
  const byHash = new Map<string, HashLook>();
  const outputsByPool = new Map<string, SkinRecord[]>();
  for (const skin of skins) {
    if (skin.skin_id && !skin.souvenir && skin.paint_index === undefined)
      addTo(variantsBySkinId, skin.skin_id, skin);
    if (!skin.weapon || skin.paint_index === undefined) continue;
    const flags = `${skin.stattrak ? 1 : 0}:${skin.souvenir ? 1 : 0}`;
    const base = `${skin.weapon.weapon_id}:${skin.paint_index}:${flags}`;
    skinByKey.set(`${base}:${skin.wear?.name ?? NO_WEAR}`, skin);
    if (skin.skin_id && !skin.souvenir) addTo(variantsBySkinId, skin.skin_id, skin);
    if (skin.market_hash_name)
      byHash.set(skin.market_hash_name, hashLook(skin, skin.category?.name));
    const tier = skin.category?.name;
    if (tier && skin.rarity && STARRED_CATEGORIES.includes(tier) && !rarityByCategory.has(tier))
      rarityByCategory.set(tier, skin.rarity);
    if (skin.souvenir) continue;
    for (const collectionId of collectionIdsOf(skin)) {
      const pool = `${collectionId}:${skin.rarity?.id}:${skin.stattrak ? 1 : 0}`;
      // skins_not_grouped has one record per wear; an outcome is the skin, not its wear.
      if (!outputsByPool.get(pool)?.some((other) => other.skin_id === skin.skin_id))
        addTo(outputsByPool, pool, skin);
    }
  }
  /** skin id -> the knives/gloves of every (non-souvenir) crate that contains it. */
  const specialsBySkin = new Map<string, SpecialRecord[]>();
  for (const crate of crates) {
    const specials = crate.contains_rare ?? [];
    if (specials.length === 0 || crate.name.includes(NAME_PREFIX.souvenirPackage)) continue;
    for (const { id } of crate.contains ?? []) {
      const known = specialsBySkin.get(id) ?? [];
      const knownIds = new Set(known.map((k) => k.id));
      for (const special of specials) if (!knownIds.has(special.id)) known.push(special);
      specialsBySkin.set(id, known);
    }
  }
  const hashSources: readonly (readonly [string, readonly NamedRecord[]])[] = [
    ["Container", crates],
    ["Key", keys],
    ["Tool", tools],
    ["Agent", agents],
    ["Collectible", collectibles],
    ["Sticker", stickers],
    ["Patch", patches],
    ["Charm", keychains],
    ["Highlight", highlights],
    ["Music Kit", music],
    ["Weapon", bases],
  ];
  for (const [category, records] of hashSources) {
    for (const record of records) {
      if (record.market_hash_name && !byHash.has(record.market_hash_name))
        // A record's own category wins, as in describe(): vanilla knives say "Knives", not "Weapon".
        byHash.set(record.market_hash_name, hashLook(record, record.category?.name ?? category));
    }
  }

  const genericByDef = byDefIndex([
    ...bases,
    ...crates,
    ...keys,
    ...tools,
    ...agents,
    ...collectibles,
  ]);
  const categoryByDef = buildDefCategoryIndex([
    ["Container", crates],
    ["Key", keys],
    ["Agent", agents],
    ["Collectible", collectibles],
    ["Tool", tools],
  ]);
  const stickerByKit = byDefIndex(stickers);
  const patchByKit = byDefIndex(patches);
  const keychainById = byDefIndex(keychains);
  const highlightById = byDefIndex(highlights);
  const musicById = byDefIndex(music);
  const graffitiByKit = new Map<number, GraffitiRecord[]>();
  for (const record of graffiti) {
    const kit = Number(record.def_index);
    addTo(graffitiByKit, kit, record);
  }

  function stickerViews(item: GcItem): StickerView[] {
    return (item.stickers ?? []).flatMap((sticker: GcSticker) => {
      const record = stickerByKit.get(sticker.sticker_id);
      return record
        ? [
            {
              name: record.name,
              imageUrl: sizedImage(record.image),
              marketHashName: record.market_hash_name ?? record.name,
              price: null,
            },
          ]
        : [];
    });
  }

  /** Charm attached to a weapon: souvenir highlight charms use the highlight attribute. */
  function charmViews(item: GcItem): CharmView[] {
    const pattern = readUInt32(item, GC_ATTRIBUTE.keychainPattern) ?? null;
    const highlight = readUInt32(item, GC_ATTRIBUTE.keychainHighlight);
    const charm = readUInt32(item, GC_ATTRIBUTE.keychainId);
    const record =
      highlight !== undefined
        ? highlightById.get(highlight)
        : charm === undefined
          ? undefined
          : keychainById.get(charm);
    return record
      ? [
          {
            name: record.name,
            imageUrl: sizedImage(record.image),
            pattern,
            videoUrl: highlight === undefined ? null : (record.video ?? null),
            marketHashName: record.market_hash_name ?? record.name,
            price: null,
          },
        ]
      : [];
  }

  function describe(item: GcItem): DescribedItem {
    const float = item.paint_wear;
    const isStatTrak = hasAttribute(item, GC_ATTRIBUTE.killEater);
    const isSouvenir = item.quality === SOUVENIR_QUALITY;
    const wearName = float === undefined ? null : wearNameFor(float);
    const kitId = item.stickers?.[0]?.sticker_id;

    let record: NamedRecord | undefined;
    let category = UNKNOWN_CATEGORY;
    let name: string | undefined;
    let marketHashName: string | undefined;
    let skinFacts: DescribedItem["skin"] = null;
    let minWear: number | null = null;
    let maxWear: number | null = null;

    if (item.paint_index !== undefined && wearName) {
      const base = `${item.def_index}:${Math.round(item.paint_index)}`;
      const skin =
        skinByKey.get(`${base}:${isStatTrak ? 1 : 0}:${isSouvenir ? 1 : 0}:${wearName}`) ??
        skinByKey.get(`${base}:0:0:${wearName}`);
      if (skin) {
        record = skin;
        minWear = skin.min_float ?? null;
        maxWear = skin.max_float ?? null;
        category = skin.category?.name ?? "Skin";
        skinFacts = {
          skinId: skin.skin_id ?? null,
          collectionIds: collectionIdsOf(skin),
          collectionNames: collectionIdsOf(skin).flatMap((id) => collectionNameById.get(id) ?? []),
          rarityId: skin.rarity?.id ?? "",
          isStatTrak: skin.stattrak === true,
          isSouvenir: skin.souvenir === true,
          minFloat: skin.min_float ?? DEFAULT_MIN_FLOAT,
          maxFloat: skin.max_float ?? DEFAULT_MAX_FLOAT,
        };
      }
    } else if (item.def_index === ITEM_DEF.sticker && kitId !== undefined) {
      record = stickerByKit.get(kitId);
      category = "Sticker";
    } else if (item.def_index === ITEM_DEF.patch && kitId !== undefined) {
      record = patchByKit.get(kitId);
      category = "Patch";
    } else if (
      (item.def_index === ITEM_DEF.sealedGraffiti || item.def_index === ITEM_DEF.graffiti) &&
      kitId !== undefined
    ) {
      const options = graffitiByKit.get(kitId) ?? [];
      const tint = readUInt32(item, GC_ATTRIBUTE.sprayTintId);
      record = options.find((g) => (g.tint?.id ?? undefined) === tint) ?? options[0];
      category = "Graffiti";
    } else if (item.def_index === ITEM_DEF.charm) {
      const sticker = readUInt32(item, GC_ATTRIBUTE.keychainSticker);
      const highlight = readUInt32(item, GC_ATTRIBUTE.keychainHighlight);
      const charm = readUInt32(item, GC_ATTRIBUTE.keychainId);
      if (sticker !== undefined) {
        const base = stickerByKit.get(sticker);
        if (base) {
          record = base;
          name = base.name.replace(NAME_PREFIX.sticker, NAME_PREFIX.slab);
        }
        category = "Sticker Slab";
      } else if (highlight !== undefined) {
        record = highlightById.get(highlight);
        category = SOUVENIR_CHARM_CATEGORY;
        // The highlights data already carries the "Souvenir Charm | " prefix.
        if (record)
          name = record.name.startsWith(NAME_PREFIX.souvenirCharm)
            ? record.name
            : `${NAME_PREFIX.souvenirCharm}${record.name}`;
      } else if (charm !== undefined) {
        record = keychainById.get(charm);
        category = "Charm";
      }
    } else if (item.def_index === ITEM_DEF.musicKit) {
      const id = readUInt32(item, GC_ATTRIBUTE.musicId);
      record = id === undefined ? undefined : musicById.get(id);
      category = "Music Kit";
    }

    if (!record) {
      record = genericByDef.get(item.def_index);
      if (record && category === UNKNOWN_CATEGORY) {
        category = record.category?.name ?? categoryForDef(item.def_index);
        if (STARRED_CATEGORIES.includes(category)) {
          const starred = record.name.startsWith(NAME_PREFIX.star)
            ? record.name
            : `${NAME_PREFIX.star}${record.name}`;
          marketHashName = starred;
          name = `${starred} | ${VANILLA_SKIN}`;
        }
      }
    }

    let terminal: TerminalView | null = null;
    if (record && category === "Container" && record.name.includes(TERMINAL.marker)) {
      const expiry = readUInt32(item, GC_ATTRIBUTE.expirationDate);
      terminal = {
        isActive: expiry !== undefined,
        expiresAt: expiry === undefined ? null : expiry * 1000,
        isFinalOffer: readUInt32(item, GC_ATTRIBUTE.questPointsRemaining) === FINAL_OFFER_POINTS,
      };
      if (terminal.isActive) {
        // Activating a Terminal keeps its def_index; only the listing name changes.
        name = record.name.replace(TERMINAL.sealed, TERMINAL.active);
        marketHashName = name;
      }
    }

    const rarity = record?.rarity ?? rarityByCategory.get(category);
    const resolvedName = name ?? record?.name ?? `Item #${item.def_index}`;
    return {
      skin: skinFacts,
      view: {
        id: item.id,
        name: resolvedName,
        marketHashName: marketHashName ?? name ?? record?.market_hash_name ?? record?.name ?? null,
        imageUrl: sizedImage(record?.image),
        rarityColor: rarity?.color ?? null,
        rarityName: rarity?.name ?? null,
        category,
        customName: item.custom_name ?? null,
        wear: float ?? null,
        paintSeed: item.paint_seed ?? null,
        paintIndex: item.paint_index ?? null,
        minWear,
        maxWear,
        wearName,
        isStatTrak,
        isSouvenir,
        stickers: item.paint_index === undefined ? [] : stickerViews(item),
        charms: item.paint_index === undefined ? [] : charmViews(item),
        pattern:
          item.def_index === ITEM_DEF.charm
            ? (readUInt32(item, GC_ATTRIBUTE.keychainPattern) ?? null)
            : null,
        terminal,
        videoUrl: category === SOUVENIR_CHARM_CATEGORY ? (record?.video ?? null) : null,
        tradableAfter:
          item.tradable_after && item.tradable_after.getTime() > Date.now()
            ? item.tradable_after.getTime()
            : null,
      },
    };
  }

  function categoryForDef(defIndex: number): string {
    return categoryByDef.get(defIndex) ?? "Weapon";
  }

  return {
    describe,
    skinImage: (hash) => sizedImage(byHash.get(hash)?.image),
    marketItem: (hash) => {
      const record = byHash.get(hash);
      if (!record) return undefined;
      const rarity =
        record.rarity ?? (record.category ? rarityByCategory.get(record.category) : undefined);
      return { imageUrl: sizedImage(record.image), rarityColor: rarity?.color ?? null };
    },
    marketHashNames: [...byHash.keys()],
    tradeUpOutputs: (collectionId, rarityId, isStatTrak) =>
      outputsByPool.get(`${collectionId}:${rarityId}:${isStatTrak ? 1 : 0}`) ?? [],
    specialsFor: (skinId) => specialsBySkin.get(skinId) ?? [],
    resolveSpecial: (special, isStatTrak, float) => {
      const variants = variantsBySkinId.get(special.id) ?? [];
      const pool = variants.filter((v) => (v.stattrak === true) === isStatTrak);
      const candidates = pool.length > 0 ? pool : variants;
      const painted = candidates.some((v) => v.wear);
      const range = candidates.find((v) => v.min_float !== undefined);
      const min = range?.min_float ?? DEFAULT_MIN_FLOAT;
      const max = range?.max_float ?? DEFAULT_MAX_FLOAT;
      const wearName = painted ? wearNameFor(min + float * (max - min)) : null;
      const variant = candidates.find((v) => (wearName ? v.wear?.name === wearName : true));
      if (!variant?.market_hash_name) return undefined;
      return {
        id: special.id,
        name: variant.name,
        marketHashName: variant.market_hash_name,
        imageUrl: sizedImage(variant.image ?? special.image),
        minFloat: range?.min_float ?? null,
        maxFloat: range?.max_float ?? null,
        wearName,
      };
    },
    resolveWear: (record, float) => {
      if (!record.weapon || record.paint_index === undefined) return undefined;
      const base = `${record.weapon.weapon_id}:${record.paint_index}:${record.stattrak ? 1 : 0}:${record.souvenir ? 1 : 0}`;
      return skinByKey.get(`${base}:${wearNameFor(float)}`);
    },
  };
}
