/** Item samples: awkward ones by hand, and a seeded pile of skins big enough to trade up. */
import { readFileSync } from "node:fs";
import { GC_ATTRIBUTE, ITEM_DEF, SOUVENIR_QUALITY } from "../../src/lib/storage/storage.config.ts";
import type { SkinRecord } from "../../server/items/catalog.types.ts";
import type { GcItem } from "../../server/steam/steam.types.ts";
import { seededRandom } from "./random.ts";
import { readFixture, reviveItem } from "./server-setup.ts";

const SKIN_COUNT = 420;
const SEEDS = { skins: 6 } as const;
const MAX_PAINT_SEED = 1000;
const SHARE = { statTrak: 0.35, souvenir: 0.03, locked: 0.04 } as const;
const AK = 7;
const UNKNOWN = 65_000;

type Attributes = NonNullable<GcItem["attribute"]>;

const uint32 = (value: number): Buffer => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return bytes;
};
const attributes = (...pairs: readonly (readonly [number, number])[]): Attributes =>
  pairs.map(([def_index, value]) => ({ def_index, value_bytes: uint32(value) }));

const ak = (over: Partial<GcItem>): Partial<GcItem> => ({
  def_index: AK,
  paint_index: 282,
  paint_wear: 0.25,
  paint_seed: 661,
  quality: 4,
  rarity: 5,
  ...over,
});

const CASES: readonly Partial<GcItem>[] = [
  ak({}),
  ak({ rarity: undefined, quality: undefined }),
  ak({ paint_wear: undefined, paint_seed: undefined }),
  ak({ paint_index: UNKNOWN }),
  ak({ paint_wear: 0 }),
  ...[0.07, 0.15, 0.38, 0.45, 1].map((wear) => ak({ paint_wear: Math.fround(wear) })),
  ak({ quality: SOUVENIR_QUALITY }),
  ak({ custom_name: 'Daily 😀 "quoted" <b>', kill_eater_value: 0, kill_eater_score_type: 0 }),
  ak({ stickers: [{ sticker_id: 76, slot: 2, wear: 0.5, scale: null }] }),
  ak({
    stickers: [
      {
        sticker_id: 76,
        slot: 0,
        wear: 0,
        scale: 1.25,
        rotation: -45,
        offset_x: 0.014,
        offset_y: -1,
      },
      { sticker_id: UNKNOWN, slot: 4 },
    ],
  }),
  ak({
    attribute: attributes([GC_ATTRIBUTE.keychainId, 11], [GC_ATTRIBUTE.keychainPattern, 72_426]),
  }),
  ak({ attribute: attributes([GC_ATTRIBUTE.keychainId, UNKNOWN]) }),
  ak({ attribute: attributes([GC_ATTRIBUTE.keychainHighlight, 1]) }),
  ak({ attribute: [{ def_index: GC_ATTRIBUTE.keychainId, value_bytes: Buffer.from([1]) }] }),
  { def_index: AK },
  { def_index: 507 },
  { def_index: 507, attribute: attributes([GC_ATTRIBUTE.killEater, 12]) },
  { def_index: UNKNOWN },
  ...[ITEM_DEF.sticker, ITEM_DEF.patch, ITEM_DEF.graffiti, ITEM_DEF.sealedGraffiti].flatMap(
    (def_index) =>
      [undefined, 76, 4550, 1653, 1697, UNKNOWN].map((sticker_id) => ({
        def_index,
        stickers: sticker_id === undefined ? [] : [{ sticker_id, slot: 0 }],
      })),
  ),
  {
    def_index: ITEM_DEF.sealedGraffiti,
    stickers: [{ sticker_id: 1697, slot: 0 }],
    attribute: attributes([GC_ATTRIBUTE.sprayTintId, 2]),
  },
  ...[
    [GC_ATTRIBUTE.keychainId, 1],
    [GC_ATTRIBUTE.keychainId, UNKNOWN],
    [GC_ATTRIBUTE.keychainHighlight, 2],
    [GC_ATTRIBUTE.keychainSticker, 76],
    [GC_ATTRIBUTE.keychainSticker, UNKNOWN],
  ].map(([id = 0, value = 0]) => ({
    def_index: ITEM_DEF.charm,
    attribute: attributes([id, value], [GC_ATTRIBUTE.keychainPattern, 5]),
  })),
  ...[1, 3, UNKNOWN].flatMap((id) => [
    { def_index: ITEM_DEF.musicKit, attribute: attributes([GC_ATTRIBUTE.musicId, id]) },
    {
      def_index: ITEM_DEF.musicKit,
      attribute: attributes([GC_ATTRIBUTE.musicId, id], [GC_ATTRIBUTE.killEater, 3]),
    },
  ]),
];

export const awkwardItems = (): GcItem[] =>
  CASES.map((item, index) => ({ id: String(30_000_000_001 + index), ...item }) as GcItem);

/** Items as globaloffensive hands them over, nulls and all, from the Steam goldens. */
export function realItems(): GcItem[] {
  const url = new URL("../../fixtures/golden/steam/items.json", import.meta.url);
  const samples = JSON.parse(readFileSync(url, "utf8")) as { readonly json: string }[];
  return samples.map(({ json }) => JSON.parse(json, reviveItem) as GcItem);
}

/** Owned skins picked from the fixture catalog, with a float inside each one's own band. */
export function skinPile(): GcItem[] {
  const random = seededRandom(SEEDS.skins);
  const skins = readFixture<SkinRecord[]>("catalog/skins_not_grouped.json").filter(
    (skin) => skin.weapon && skin.paint_index != null,
  );
  return Array.from({ length: SKIN_COUNT }, (_, index) => {
    const skin = skins[Math.floor(random() * skins.length)];
    if (!skin?.weapon) throw new Error("The fixture catalog has no skins");
    const min = skin.min_float ?? 0;
    const max = skin.max_float ?? 1;
    const isStatTrak = random() < SHARE.statTrak;
    return {
      id: String(50_000_000_000 + index),
      def_index: skin.weapon.weapon_id,
      paint_index: Number(skin.paint_index),
      paint_seed: Math.floor(random() * MAX_PAINT_SEED),
      paint_wear: Math.fround(min + random() * (max - min)),
      quality: random() < SHARE.souvenir ? SOUVENIR_QUALITY : 4,
      ...(random() < SHARE.locked ? { tradable_after: new Date("2026-11-25T08:00:00Z") } : {}),
      ...(isStatTrak ? { attribute: attributes([GC_ATTRIBUTE.killEater, index]) } : {}),
    } as unknown as GcItem;
  });
}
