import type { FieldShape } from "./catalog.types.ts";

/**
 * The item data fields the server reads, across all catalog files. Everything else
 * (descriptions and the like) is dropped before it is kept in memory or cached.
 * Add a field here before reading it from a catalog record.
 */
export const CATALOG_FIELDS = {
  id: true,
  name: true,
  def_index: true,
  image: true,
  video: true,
  market_hash_name: true,
  paint_index: true,
  phase: true,
  stattrak: true,
  souvenir: true,
  skin_id: true,
  min_float: true,
  max_float: true,
  category: { name: true },
  rarity: { id: true, name: true, color: true },
  weapon: { weapon_id: true },
  wear: { name: true },
  tint: { id: true },
  contains: { id: true },
  contains_rare: {
    id: true,
    name: true,
    image: true,
    paint_index: true,
    phase: true,
  },
} as const satisfies FieldShape;

/**
 * How long after loading before old cache rows are rewritten in the current form. The rewrite
 * blocks the event loop, so it waits until the app has started and drawn its first view.
 */
export const CACHE_REWRITE_DELAY_MS = 10_000;

/** What a cached row escapes. Control characters are already escaped by JSON.stringify. */
export const NON_ASCII = /[\u0080-\uffff]/g;
export const UNICODE_ESCAPE = { radix: 16, digits: 4 } as const;

/**
 * Cached rows hold only the fields above, so each file records which field list it was cut with.
 * Rows cut with another list are refetched. Rows with no record predate slimming and hold every field.
 */
export const CATALOG_FIELDS_KEY_PREFIX = "catalog-fields:";
export const CATALOG_FIELDS_SIGNATURE = JSON.stringify(CATALOG_FIELDS);
