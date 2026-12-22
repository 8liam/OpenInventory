/**
 * Downloads the public item catalog and price feeds the app itself uses and writes the slimmed
 * copies under `fixtures/parity/{catalog,feeds}`. Needs the network, and only has to be run again to
 * change what the fixture covers (prices move, so the goldens must then be recorded again too).
 *
 *   node scripts/parity/fixture-upstream.ts
 */
import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { ITEM_DATA, PRICE_DATA } from "../../src/lib/storage/storage.config.ts";
import { project, toAsciiJson } from "../../server/items/catalog-project.ts";
import { CATALOG_FIELDS } from "../../server/items/catalog.config.ts";
import {
  AGENT_COUNT,
  CATALOG_FILES,
  COLLECTIBLES,
  COLLECTIONS,
  CRATES,
  GRAFFITI_KITS,
  GRAFFITI_TINTS_KEPT,
  HIGHLIGHT_IDS,
  IMAGE_ID_LENGTH,
  KEYCHAIN_IDS,
  KEYS,
  MUSIC_KIT_IDS,
  PATCH_COUNT,
  PRICE_FEEDS,
  SKINS,
  STICKERS,
  UNPRICED,
} from "./fixture-upstream.config.ts";
import { PATHS } from "./parity.config.ts";

type CatalogRecord = {
  readonly id: string;
  readonly name: string;
  readonly def_index?: string | number;
  readonly skin_id?: string;
  readonly market_hash_name?: string | null;
  readonly contains?: readonly { readonly id: string }[];
  readonly contains_rare?: readonly { readonly id: string }[];
};
type CatalogFile = (typeof CATALOG_FILES)[number];

const ECONOMY_IMAGE = /(\/economy\/image\/)([^"/]+)/g;

async function fetchJson<T>(url: string): Promise<T> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url} returned ${response.status}`);
  return (await response.json()) as T;
}

/** One record per line, so a change to the fixture reads as a diff. */
const lines = (records: readonly unknown[]) => `[\n${records.map(toAsciiJson).join(",\n")}\n]\n`;

const shortImages = (json: string) =>
  json.replace(
    ECONOMY_IMAGE,
    (_match, marker: string, hash: string) =>
      marker + createHash("sha1").update(hash).digest("hex").slice(0, IMAGE_ID_LENGTH),
  );

const source = Object.fromEntries(
  await Promise.all(
    CATALOG_FILES.map(async (file) => [
      file,
      await fetchJson<CatalogRecord[]>(`${ITEM_DATA.baseUrl}/${file}.json`),
    ]),
  ),
) as Record<CatalogFile, CatalogRecord[]>;

const named = (file: CatalogFile, names: readonly string[]) => {
  const kept = source[file].filter((record) => names.includes(record.name));
  const missing = names.filter((name) => !kept.some((record) => record.name === name));
  if (missing.length > 0) throw new Error(`${file} no longer has: ${missing.join(", ")}`);
  return kept;
};
const byDef = (file: CatalogFile, ids: readonly string[]) =>
  source[file].filter((record) => ids.includes(String(record.def_index)));

const collectionSkins = new Set(
  named("collections", COLLECTIONS).flatMap((c) => (c.contains ?? []).map((skin) => skin.id)),
);
const finishOf = (name: string) =>
  name
    .replace(/ \([^()]+\)$/, "")
    .replace("StatTrak™ ", "")
    .replace("Souvenir ", "");
const skins = source.skins_not_grouped.filter(
  (skin) =>
    collectionSkins.has(skin.skin_id ?? "") ||
    (SKINS as readonly string[]).includes(finishOf(skin.name)),
);
const skinIds = new Set(skins.map((skin) => skin.skin_id));

const kept: Record<CatalogFile, readonly CatalogRecord[]> = {
  skins_not_grouped: skins,
  base_weapons: source.base_weapons,
  crates: named("crates", CRATES).map((crate) => ({
    ...crate,
    // A case's knife pool is hundreds of records, so only the finishes kept above stay in it.
    contains_rare: (crate.contains_rare ?? []).filter((special) => skinIds.has(special.id)),
  })),
  keys: named("keys", KEYS),
  tools: source.tools,
  agents: source.agents.slice(0, AGENT_COUNT),
  collectibles: named("collectibles", COLLECTIBLES),
  stickers: named("stickers", STICKERS),
  patches: source.patches.slice(0, PATCH_COUNT),
  graffiti: GRAFFITI_KITS.flatMap((kit) => byDef("graffiti", [kit]).slice(0, GRAFFITI_TINTS_KEPT)),
  keychains: byDef("keychains", KEYCHAIN_IDS),
  highlights: byDef("highlights", HIGHLIGHT_IDS),
  music_kits: byDef("music_kits", MUSIC_KIT_IDS),
  collections: source.collections.filter((c) => (c.contains ?? []).some((s) => skinIds.has(s.id))),
};

await mkdir(PATHS.catalog, { recursive: true });
await mkdir(PATHS.feeds, { recursive: true });
const marketNames = new Set<string>();
for (const file of CATALOG_FILES) {
  const slim = kept[file].map((record) => project(record, CATALOG_FIELDS));
  await writeFile(join(PATHS.catalog, `${file}.json`), shortImages(lines(slim)));
  for (const { market_hash_name: name } of kept[file]) if (name) marketNames.add(name);
}

for (const feed of PRICE_FEEDS) {
  const prices = await fetchJson<Record<string, unknown>>(`${PRICE_DATA.baseUrl}/${feed}.json`);
  const rows = Object.entries(prices).filter(
    ([name]) =>
      feed === PRICE_DATA.ratesFile ||
      (marketNames.has(name) && !(UNPRICED as readonly string[]).includes(name)),
  );
  const body = rows.map(([name, value]) => `${toAsciiJson(name)}:${toAsciiJson(value)}`);
  await writeFile(join(PATHS.feeds, `${feed}.json`), `{\n${body.join(",\n")}\n}\n`);
}
console.log(`${marketNames.size} market items kept`);
