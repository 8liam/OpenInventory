/** Inputs for the Steam goldens. Every account, token and id here is made up. */
import type { ItemSample } from "./steam.types.ts";

export const STEAM_ID = "76561198000000001";
export const HOSTNAME = "openinventory-golden";
export const CASKET_ID = "30355550178";

/** Little-endian bytes of a CS2 item attribute value. */
export function u32(value: number): Buffer {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value >>> 0);
  return bytes;
}

export function f32(value: number): Buffer {
  const bytes = Buffer.alloc(4);
  bytes.writeFloatLE(value);
  return bytes;
}

/** String attributes hold a small protobuf message: tag, length, text. */
export function text(value: string): Buffer {
  const utf8 = Buffer.from(value, "utf8");
  return Buffer.concat([Buffer.from([0x0a, utf8.length]), utf8]);
}

const attr = (def_index: number, value_bytes: Buffer) => ({ def_index, value_bytes });

const weapon = {
  id: "30355550001",
  account_id: 39734273,
  inventory: 17,
  def_index: 7,
  quantity: 1,
  level: 1,
  quality: 4,
  flags: 0,
  origin: 8,
  rarity: 5,
} as const;

export const ITEM_SAMPLES: readonly ItemSample[] = [
  { name: "bare item, most fields absent", item: { id: "5", def_index: 4001 } },
  {
    name: "explicit zeroes stay zeroes",
    item: {
      ...weapon,
      inventory: 0,
      quality: 0,
      flags: 0,
      origin: 0,
      style: 0,
      original_id: "0",
      in_use: false,
      rarity: 0,
    },
  },
  {
    name: "painted weapon",
    item: {
      ...weapon,
      original_id: "30000000001",
      attribute: [attr(6, f32(282)), attr(7, f32(661.9)), attr(8, f32(0.15463))],
    },
  },
  {
    name: "wear that needs every float digit",
    item: { ...weapon, attribute: [attr(6, f32(44)), attr(7, f32(0)), attr(8, f32(0.0001234567))] },
  },
  { name: "new item has no position", item: { ...weapon, inventory: 0x40000003 } },
  { name: "position keeps the low 16 bits", item: { ...weapon, inventory: 0x80012345 } },
  { name: "name tag field", item: { ...weapon, custom_name: "Tagged", custom_desc: "Desc" } },
  {
    name: "name tag attribute",
    item: { ...weapon, attribute: [attr(111, text("Été 🔪"))] },
  },
  {
    name: "name tag field wins over the attribute",
    item: { ...weapon, custom_name: "Field", attribute: [attr(111, text("Attribute"))] },
  },
  {
    name: "StatTrak with quest id",
    item: {
      ...weapon,
      quality: 9,
      attribute: [attr(80, u32(1337)), attr(81, u32(0)), attr(168, u32(42))],
    },
  },
  {
    name: "trade hold",
    item: { ...weapon, attribute: [attr(75, u32(1_766_390_400))] },
  },
  {
    name: "stickers with wear, scale, rotation and offsets",
    item: {
      ...weapon,
      attribute: [
        attr(113, u32(5032)),
        attr(114, f32(0.25)),
        attr(115, f32(1.5)),
        attr(116, f32(-12.5)),
        attr(278, f32(0.0312)),
        attr(279, f32(-0.0021)),
        attr(290, u32(3)),
        attr(117, u32(76)),
        attr(133, u32(9001)),
        attr(288, f32(0.5)),
      ],
    },
  },
  {
    name: "charm attributes pass through",
    item: {
      ...weapon,
      attribute: [
        attr(299, u32(17)),
        attr(306, u32(4211)),
        attr(314, u32(2)),
        attr(321, u32(77)),
        { def_index: 300, value: 9, value_bytes: f32(1.25) },
        { def_index: 301 },
      ],
    },
  },
  {
    name: "equipped",
    item: {
      ...weapon,
      equipped_state: [{ new_class: 2, new_slot: 15 }, { new_class: 3 }],
    },
  },
  {
    name: "interior item",
    item: { ...weapon, interior_item: { id: "9", def_index: 1, attribute: [attr(6, f32(3))] } },
  },
  {
    name: "storage unit with items",
    item: {
      ...weapon,
      id: CASKET_ID,
      def_index: 1201,
      custom_name: "Vault",
      attribute: [attr(270, u32(2)), attr(271, u32(1_700_000_000))],
    },
  },
  { name: "storage unit never used", item: { ...weapon, id: "77", def_index: 1201 } },
  {
    name: "item inside a storage unit",
    item: {
      ...weapon,
      id: "30355550002",
      attribute: [
        attr(272, u32(Number(BigInt(CASKET_ID) & 0xffffffffn))),
        attr(273, u32(Number(BigInt(CASKET_ID) >> 32n))),
      ],
    },
  },
  {
    name: "half a casket id is no casket",
    item: { ...weapon, attribute: [attr(272, u32(5))] },
  },
];

/** How many made-up texts of each kind get only a hash of their SVG recorded. */
export const QR_HASHED_CHALLENGES = 200;
export const QR_HASHED_MIXTURES = 200;

/** Real challenge URLs look like the first two; the rest reach the other encoding modes. */
export const QR_TEXTS: readonly string[] = [
  "https://s.team/q/1/12893471203948712034",
  "https://s.team/q/1/9876543210",
  "https://s.team/q/2/1",
  "https://s.team/q/1/00000000000000000000",
  "HELLO WORLD 12345",
  "0123456789",
  "a",
  // The bit count that npm gets slightly wrong decides how these two are split.
  "77777KKKKKKKKKKKKKK777777777KKkkkkkK",
  "KKKKKKKKKKKK77777kkkkkkkkKKKKK77777kkkkkkkkkkkkkk",
  "Ünïcode ABC 1234567890 é",
  "https://example.com/a/long/enough/path/to/reach/version/seven?with=ABCDEFGHIJ0123456789&and=some-more-text-to-fill-it&n=1234567890123456789012345",
];
