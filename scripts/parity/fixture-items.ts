/** The two accounts' Game Coordinator items, chosen so every row and card the UI can draw appears. */
import { ACCOUNTS, CLOCK_MS } from "./parity.config.ts";

type BufferJson = { readonly type: "Buffer"; readonly data: readonly number[] };
type Attribute = { readonly def_index: number; readonly value_bytes: BufferJson };
type Sticker = {
  readonly slot: number;
  readonly sticker_id: number;
  readonly wear?: number | null;
  readonly scale?: number | null;
  readonly rotation?: number | null;
  readonly offset_x?: number;
  readonly offset_y?: number;
};
/** A GC item as the app stores it: Buffers as `{type,data}` and dates as ISO strings. */
export type FixtureItem = {
  readonly id: string;
  readonly def_index: number;
  readonly quality?: number;
  readonly rarity?: number;
  readonly paint_index?: number;
  readonly paint_seed?: number;
  readonly paint_wear?: number;
  readonly kill_eater_value?: number;
  readonly kill_eater_score_type?: number;
  readonly custom_name?: string;
  readonly tradable_after?: string;
  readonly attribute?: readonly Attribute[];
  readonly stickers?: readonly Sticker[];
};
export type FixtureUnit = {
  readonly id: string;
  readonly name: string;
  /** What Steam reports, which can differ from the contents below (a nearly full unit needs no 990 rows). */
  readonly itemCount: number;
  readonly items: readonly FixtureItem[];
};
export type FixtureOffer = {
  /** The Terminal's questPointsRemaining while this offer is on the table. */
  readonly points: number;
  readonly items: readonly FixtureItem[];
};
export type FixtureAccount = {
  readonly session: {
    readonly refreshToken: string;
    readonly accountName: string;
    readonly steamId: string;
    readonly displayName: string;
  };
  readonly inventory: readonly FixtureItem[];
  readonly units: readonly FixtureUnit[];
  readonly offers: Readonly<Record<string, readonly FixtureOffer[]>>;
};

const HOUR_MS = 3_600_000;
const QUALITY = { unique: 4, star: 3, strange: 9, souvenir: 12 } as const;
const ATTRIBUTE = {
  killEater: 80,
  musicId: 166,
  points: 169,
  expiry: 183,
  sprayTint: 233,
  charm: 299,
  charmPattern: 306,
  highlight: 314,
  purchasePrice: 316,
  charmSticker: 321,
} as const;
const FINAL_OFFER_POINTS = 4_294_967_291;
const DEF = {
  sticker: 1209,
  musicKit: 1314,
  sealedGraffiti: 1348,
  graffiti: 1349,
  charm: 1355,
  patch: 4609,
  genesis: 5176,
  deadHand: 5181,
} as const;

let nextId = 41_000_000_000;
const id = () => String((nextId += 7));

function uint32(value: number): BufferJson {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return { type: "Buffer", data: [...bytes] };
}
const attribute = (def_index: number, value: number): Attribute => ({
  def_index,
  value_bytes: uint32(value),
});

type GunOptions = {
  readonly statTrak?: number;
  readonly souvenir?: boolean;
  readonly star?: boolean;
  readonly rarity?: number;
  readonly name?: string;
  readonly lockedHours?: number;
  readonly stickers?: readonly (number | Sticker)[];
  readonly charm?: { readonly id: number; readonly pattern?: number };
  readonly highlight?: { readonly id: number; readonly pattern: number };
  readonly price?: number;
};

function gun(
  def_index: number,
  paint_index: number,
  wear: number,
  paint_seed: number,
  options: GunOptions = {},
): FixtureItem {
  const { statTrak, souvenir, star, name, lockedHours, stickers, charm, highlight } = options;
  const attributes = [
    ...(statTrak === undefined ? [] : [attribute(ATTRIBUTE.killEater, statTrak)]),
    ...(charm ? [attribute(ATTRIBUTE.charm, charm.id)] : []),
    ...(charm?.pattern === undefined ? [] : [attribute(ATTRIBUTE.charmPattern, charm.pattern)]),
    ...(highlight
      ? [
          attribute(ATTRIBUTE.highlight, highlight.id),
          attribute(ATTRIBUTE.charmPattern, highlight.pattern),
        ]
      : []),
    ...(options.price === undefined ? [] : [attribute(ATTRIBUTE.purchasePrice, options.price)]),
  ];
  return {
    id: id(),
    def_index,
    quality: souvenir
      ? QUALITY.souvenir
      : star
        ? QUALITY.star
        : statTrak === undefined
          ? QUALITY.unique
          : QUALITY.strange,
    rarity: options.rarity ?? 4,
    paint_index,
    paint_seed,
    // The GC sends a 32-bit float, so its digits past the seventh are part of what is shown.
    paint_wear: Math.fround(wear),
    ...(statTrak === undefined ? {} : { kill_eater_value: statTrak, kill_eater_score_type: 0 }),
    ...(name === undefined ? {} : { custom_name: name }),
    ...(lockedHours === undefined
      ? {}
      : { tradable_after: new Date(CLOCK_MS + lockedHours * HOUR_MS).toISOString() }),
    ...(attributes.length > 0 ? { attribute: attributes } : {}),
    stickers: (stickers ?? []).map((sticker, slot) =>
      typeof sticker === "number" ? { slot, sticker_id: sticker } : sticker,
    ),
  };
}

const plain = (def_index: number, attributes: readonly Attribute[] = []): FixtureItem => ({
  id: id(),
  def_index,
  quality: QUALITY.unique,
  ...(attributes.length > 0 ? { attribute: attributes } : {}),
});
const kit = (
  def_index: number,
  sticker_id: number,
  attributes: readonly Attribute[] = [],
): FixtureItem => ({ ...plain(def_index, attributes), stickers: [{ slot: 0, sticker_id }] });
const copies = (count: number, make: (index: number) => FixtureItem): FixtureItem[] =>
  Array.from({ length: count }, (_, index) => make(index));

const sealedGenesis = plain(DEF.genesis);
const sealedDeadHand = plain(DEF.deadHand);
const DAY_HOURS = 24;
const expiry = (hours: number) =>
  attribute(ATTRIBUTE.expiry, Math.floor((CLOCK_MS + hours * HOUR_MS) / 1000));
const activeTerminal = plain(DEF.genesis, [
  expiry(3 * DAY_HOURS + 5),
  attribute(ATTRIBUTE.points, 3),
]);
const finalTerminal = plain(DEF.deadHand, [
  expiry(0.5),
  attribute(ATTRIBUTE.points, FINAL_OFFER_POINTS),
]);
const storedTerminal = plain(DEF.genesis);

const mainInventory: readonly FixtureItem[] = [
  // Knives and gloves: phases, pattern tiers, vanilla, StatTrak.
  gun(507, 419, 0.0123, 239, { star: true, rarity: 6 }),
  gun(507, 415, 0.0088, 77, { star: true, rarity: 6, name: "Red Moon" }),
  gun(507, 417, 0.0312, 500, { star: true, rarity: 6, statTrak: 1337 }),
  gun(507, 38, 0.0241, 412, { star: true, rarity: 6 }),
  gun(515, 568, 0.0171, 900, { star: true, rarity: 6 }),
  gun(500, 413, 0.0333, 16, { star: true, rarity: 6, lockedHours: 5 * DAY_HOURS }),
  { ...plain(507), quality: QUALITY.star, rarity: 6 },
  { ...plain(507, [attribute(ATTRIBUTE.killEater, 12)]), quality: QUALITY.star, rarity: 6 },
  gun(5034, 1415, 0.4712, 11, { star: true, rarity: 6 }),
  gun(5033, 10052, 0.2154, 24, { star: true, rarity: 6 }),
  gun(5032, 10054, 0.7981, 640, { star: true, rarity: 6 }),
  // Rifles with everything the row can carry.
  gun(7, 44, 0.1822, 661, { rarity: 5, stickers: [76, 76, 60, 56] }),
  gun(7, 44, 0.6011, 42, { rarity: 5, statTrak: 0 }),
  gun(7, 282, 0.1512, 120, {
    rarity: 5,
    statTrak: 48_213,
    name: "Line in the sand 🟥",
    charm: { id: 11, pattern: 71_402 },
    stickers: [
      {
        slot: 0,
        sticker_id: 37,
        wear: 0,
        scale: 1,
        rotation: 0,
        offset_x: 0.014,
        offset_y: -0.002,
      },
      { slot: 2, sticker_id: 103, wear: 0.37, scale: null, rotation: -12.5 },
      { slot: 4, sticker_id: 11318 },
    ],
  }),
  gun(16, 309, 0.0612, 333, { rarity: 7, charm: { id: 7, pattern: 5 }, stickers: [108] }),
  gun(9, 344, 0.0691, 7, {
    souvenir: true,
    rarity: 6,
    stickers: [69, 75, 93, 47],
    highlight: { id: 1, pattern: 20_117 },
  }),
  gun(9, 279, 0.9311, 88, { rarity: 6, lockedHours: 30 }),
  gun(9, 279, 0.2604, 818, { rarity: 6, statTrak: 9, lockedHours: -2 }),
  gun(9, 51, 0.0055, 302, { rarity: 6 }),
  gun(2, 139, 0.8088, 190, { souvenir: true, rarity: 4, stickers: [69, 47] }),
  gun(7, 9999, 0.31, 1, { rarity: 3 }),
  // Covert trade-up inputs, five of one kind.
  gun(60, 430, 0.1401, 10, { rarity: 6 }),
  gun(17, 433, 0.0702, 20, { rarity: 6 }),
  gun(17, 433, 0.4102, 21, { rarity: 6 }),
  gun(16, 695, 0.3603, 30, { rarity: 6 }),
  gun(7, 1087, 0.0504, 40, { rarity: 6 }),
  // Mil-Spec inputs across the wears, plain and StatTrak, more than one contract's worth.
  ...copies(6, (i) => gun(7, 422, 0.02 + i * 0.13, 100 + i, { rarity: 3 })),
  ...copies(4, (i) => gun(29, 434, 0.03 + i * 0.12, 200 + i, { rarity: 3 })),
  ...copies(3, (i) => gun(1, 425, 0.05 + i * 0.1, 300 + i, { rarity: 3 })),
  ...copies(3, (i) => gun(33, 423, 0.07 + i * 0.14, 400 + i, { rarity: 3, statTrak: 5 * i })),
  gun(36, 426, 0.21, 501, { rarity: 3 }),
  gun(34, 329, 0.11, 502, { rarity: 3 }),
  // Lower and higher tiers.
  gun(19, 100, 0.33, 601, { rarity: 1 }),
  gun(17, 333, 0.12, 602, { rarity: 1 }),
  gun(27, 32, 0.0421, 603, { rarity: 2 }),
  gun(9, 424, 0.0811, 604, { rarity: 4 }),
  gun(24, 436, 0.2712, 605, { rarity: 4 }),
  gun(3, 427, 0.2212, 606, { rarity: 5 }),
  gun(10, 429, 0.4312, 607, { rarity: 5 }),
  gun(4, 1348, 0.0912, 608, { rarity: 5 }),
  // Everything that is not a skin.
  sealedGenesis,
  sealedDeadHand,
  activeTerminal,
  finalTerminal,
  ...copies(3, () => plain(4089)),
  plain(4471),
  plain(4027),
  plain(4015),
  plain(1203),
  plain(1200),
  plain(4613),
  plain(4711),
  plain(874),
  kit(DEF.sticker, 76),
  kit(DEF.sticker, 11317),
  kit(DEF.sticker, 108),
  kit(DEF.patch, 4551),
  kit(DEF.sealedGraffiti, 1653),
  kit(DEF.sealedGraffiti, 1697, [attribute(ATTRIBUTE.sprayTint, 5)]),
  kit(DEF.graffiti, 1698),
  plain(DEF.charm, [attribute(ATTRIBUTE.charm, 29), attribute(ATTRIBUTE.charmPattern, 88_001)]),
  plain(DEF.charm, [attribute(ATTRIBUTE.charm, 7)]),
  plain(DEF.charm, [attribute(ATTRIBUTE.highlight, 2), attribute(ATTRIBUTE.charmPattern, 3)]),
  plain(DEF.charm, [attribute(ATTRIBUTE.charmSticker, 60)]),
  plain(DEF.musicKit, [attribute(ATTRIBUTE.musicId, 3)]),
  plain(DEF.musicKit, [attribute(ATTRIBUTE.musicId, 4), attribute(ATTRIBUTE.killEater, 210)]),
  plain(DEF.musicKit, [attribute(ATTRIBUTE.musicId, 1)]),
  // An item released after the catalog was fetched.
  plain(65_001),
];

const mainUnits: readonly FixtureUnit[] = [
  {
    id: "40000000001",
    name: "Play skins",
    itemCount: 13,
    items: [
      ...copies(4, (i) => gun(29, 434, 0.08 + i * 0.09, 700 + i, { rarity: 3 })),
      ...copies(2, (i) => gun(28, 432, 0.11 + i * 0.05, 710 + i, { rarity: 3 })),
      gun(7, 282, 0.1004, 720, { rarity: 5 }),
      gun(7, 282, 0.6991, 721, { rarity: 5 }),
      gun(61, 332, 0.2311, 722, { rarity: 2 }),
      gun(9, 279, 0.4011, 723, { rarity: 6 }),
      kit(DEF.sticker, 107),
      plain(4613),
      storedTerminal,
    ],
  },
  {
    id: "40000000002",
    name: "Cases & capsules",
    itemCount: 9,
    items: [...copies(6, () => plain(4089)), ...copies(2, () => plain(4001)), plain(4015)],
  },
  {
    id: "40000000003",
    name: "Nearly full",
    itemCount: 999,
    items: copies(2, () => kit(DEF.sticker, 47)),
  },
  { id: "40000000004", name: "Empty unit", itemCount: 0, items: [] },
];

const offer = (def: number, paint: number, wear: number, seed: number, price: number) =>
  gun(def, paint, wear, seed, { rarity: 5, price });
const firstOffer = offer(9, 1346, 0.1022, 55, 4_225);
const secondOffer = offer(4, 1348, 0.3344, 56, 1_310);
const lastOffer = offer(7, 1352, 0.0177, 57, 91_999);
const finalOffer = offer(34, 1341, 0.5012, 58, 199);

export const FIXTURE_ACCOUNTS: Readonly<Record<string, FixtureAccount>> = {
  [ACCOUNTS.main]: {
    session: {
      refreshToken: "fixture-token",
      accountName: "parity_main",
      steamId: ACCOUNTS.main,
      displayName: "Parity Main",
    },
    inventory: mainInventory,
    units: mainUnits,
    offers: {
      [activeTerminal.id]: [
        { points: 3, items: [firstOffer] },
        { points: 2, items: [secondOffer, firstOffer] },
        { points: FINAL_OFFER_POINTS, items: [lastOffer, secondOffer, firstOffer] },
      ],
      [finalTerminal.id]: [{ points: FINAL_OFFER_POINTS, items: [finalOffer] }],
    },
  },
  [ACCOUNTS.trade]: {
    session: {
      refreshToken: "fixture-token",
      accountName: "parity_trade",
      steamId: ACCOUNTS.trade,
      displayName: "A very long Steam persona name",
    },
    inventory: [
      gun(507, 409, 0.0211, 31, { star: true, rarity: 6 }),
      gun(9, 279, 0.3301, 32, { rarity: 6 }),
      gun(13, 428, 0.1322, 33, { rarity: 5 }),
      gun(16, 309, 0.0721, 34, { rarity: 7 }),
      plain(4089),
      kit(DEF.sticker, 103),
      plain(DEF.deadHand),
    ],
    units: [
      {
        id: "40000000011",
        name: "Trade stock",
        itemCount: 3,
        items: copies(3, (i) => gun(33, 423, 0.1 + i * 0.1, 800 + i, { rarity: 3 })),
      },
    ],
    offers: {},
  },
  [ACCOUNTS.added]: {
    session: {
      refreshToken: "fixture-token",
      accountName: "parity_added",
      steamId: ACCOUNTS.added,
      displayName: "Freshly added",
    },
    inventory: [gun(7, 282, 0.2512, 900, { rarity: 5 })],
    units: [],
    offers: {},
  },
};

/** Notes by item, on a loose item and one in a unit. */
export const FIXTURE_NOTES: readonly (readonly [string, string, string])[] = [
  [ACCOUNTS.main, mainInventory[11]?.id ?? "", "Blue gem, do not trade up"],
  [
    ACCOUNTS.main,
    mainInventory[13]?.id ?? "",
    "Bought from a friend in 2019.\nAsking price is firm, and this note is long enough that the chip has to cut it off.",
  ],
  [ACCOUNTS.main, mainUnits[0]?.items[6]?.id ?? "", "Lowest float I own"],
  [ACCOUNTS.trade, "41999999999", "Left behind by an item that was sold"],
];
