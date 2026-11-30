/** Steam link and wire constants for CS2 "masked" inspect links (a CEconItemPreviewDataBlock in hex). */
export const INSPECT_LINK = {
  /** Prefix of the `steam://` URL; the encoded hex follows it. */
  urlPrefix: "steam://run/730//+csgo_econ_action_preview%20",
  /** The masked payload starts with this version byte. */
  versionByte: 0,
  /** SteamID64 of account id 0; subtract it to get the 32-bit account id. */
  steamId64Base: 76561197960265728n,
  /** Slot a charm occupies in the keychain list. */
  charmSlot: 0,
  /** Attribute ids on the GC item that describe an attached charm. */
  attribute: { charmId: 299, charmPattern: 306 },
} as const;

/** Field numbers of CEconItemPreviewDataBlock and its nested Sticker message. */
export const PREVIEW_FIELD = {
  accountId: 1,
  itemId: 2,
  defIndex: 3,
  paintIndex: 4,
  rarity: 5,
  quality: 6,
  paintWear: 7,
  paintSeed: 8,
  killEaterScoreType: 9,
  killEaterValue: 10,
  customName: 11,
  stickers: 12,
  keychains: 20,
} as const;

export const PREVIEW_STICKER_FIELD = {
  slot: 1,
  stickerId: 2,
  wear: 3,
  scale: 4,
  rotation: 5,
  offsetX: 7,
  offsetY: 8,
  pattern: 10,
} as const;

export const WIRE_TYPE = { varint: 0, fixed32: 5, lengthDelimited: 2 } as const;
