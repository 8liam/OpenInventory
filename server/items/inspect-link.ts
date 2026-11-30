import { crc32 } from "node:zlib";
import {
  INSPECT_LINK,
  PREVIEW_FIELD,
  PREVIEW_STICKER_FIELD,
  WIRE_TYPE,
} from "./inspect-link.config.ts";
import type { EncodedField } from "./inspect-link.types.ts";
import type { GcItem } from "../steam/steam.types.ts";
import { readUInt32 } from "./catalog.ts";

const tag = (field: number, wireType: number): bigint => BigInt((field << 3) | wireType);

function varintBytes(value: bigint): number[] {
  const bytes: number[] = [];
  let rest = value;
  while (rest >= 0x80n) {
    bytes.push(Number(rest & 0x7fn) | 0x80);
    rest >>= 7n;
  }
  bytes.push(Number(rest));
  return bytes;
}

const varintField = (field: number, value: bigint | number): EncodedField =>
  Uint8Array.from([...varintBytes(tag(field, WIRE_TYPE.varint)), ...varintBytes(BigInt(value))]);

function floatField(field: number, value: number): EncodedField {
  const bytes = Buffer.alloc(4);
  bytes.writeFloatLE(value);
  return Uint8Array.from([...varintBytes(tag(field, WIRE_TYPE.fixed32)), ...bytes]);
}

function bytesField(field: number, value: Uint8Array): EncodedField {
  return Uint8Array.from([
    ...varintBytes(tag(field, WIRE_TYPE.lengthDelimited)),
    ...varintBytes(BigInt(value.length)),
    ...value,
  ]);
}

const concat = (fields: readonly EncodedField[]): Uint8Array =>
  Uint8Array.from(fields.flatMap((field) => [...field]));

/** The paint wear is a float on the GC item but travels as its raw 32-bit pattern. */
function wearBits(wear: number): number {
  const bytes = Buffer.alloc(4);
  bytes.writeFloatLE(wear);
  return bytes.readUInt32LE();
}

type StickerFields = NonNullable<GcItem["stickers"]>[number];

function stickerMessage(sticker: StickerFields): Uint8Array {
  const { slot, stickerId, wear, scale, rotation, offsetX, offsetY } = PREVIEW_STICKER_FIELD;
  const floats: readonly (readonly [number, number | null | undefined])[] = [
    [wear, sticker.wear],
    [scale, sticker.scale],
    [rotation, sticker.rotation],
    [offsetX, sticker.offset_x],
    [offsetY, sticker.offset_y],
  ];
  return concat([
    varintField(slot, sticker.slot ?? 0),
    varintField(stickerId, sticker.sticker_id),
    ...floats.flatMap(([field, value]) =>
      value === null || value === undefined ? [] : [floatField(field, value)],
    ),
  ]);
}

function charmMessage(item: GcItem): Uint8Array | null {
  const charmId = readUInt32(item, INSPECT_LINK.attribute.charmId);
  if (charmId === undefined) return null;
  const pattern = readUInt32(item, INSPECT_LINK.attribute.charmPattern);
  return concat([
    varintField(PREVIEW_STICKER_FIELD.slot, INSPECT_LINK.charmSlot),
    varintField(PREVIEW_STICKER_FIELD.stickerId, charmId),
    ...(pattern === undefined ? [] : [varintField(PREVIEW_STICKER_FIELD.pattern, pattern)]),
  ]);
}

/** Wraps the encoded block the way the game expects: version byte first, checksum last. */
function mask(payload: Uint8Array): string {
  const buffer = Buffer.from([INSPECT_LINK.versionByte, ...payload]);
  const crc = BigInt(crc32(buffer));
  // BigInt keeps the product exact: `payload.length * crc` overflows the 32-bit range of `^`.
  const checksum = BigInt.asUintN(32, (crc & 0xffffn) ^ (BigInt(payload.length) * crc));
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(Number(checksum));
  return Buffer.concat([buffer, tail]).toString("hex").toUpperCase();
}

/**
 * Opens the item in CS2's inspect screen. Built from the item's own GC data, so it needs no
 * Steam round trip. Null for items with no paint (nothing for the screen to show).
 */
export function buildInspectLink(item: GcItem, steamId: string): string | null {
  if (item.paint_index === undefined) return null;
  const accountId = BigInt(steamId) - INSPECT_LINK.steamId64Base;
  if (accountId < 0n) return null;
  const f = PREVIEW_FIELD;
  const fields: EncodedField[] = [
    varintField(f.accountId, accountId),
    varintField(f.itemId, BigInt(item.id)),
    varintField(f.defIndex, item.def_index),
    varintField(f.paintIndex, Math.round(item.paint_index)),
    ...(item.rarity === undefined ? [] : [varintField(f.rarity, item.rarity)]),
    ...(item.quality === undefined ? [] : [varintField(f.quality, item.quality)]),
    ...(item.paint_wear === undefined ? [] : [varintField(f.paintWear, wearBits(item.paint_wear))]),
    ...(item.paint_seed === undefined ? [] : [varintField(f.paintSeed, item.paint_seed)]),
    ...(item.kill_eater_score_type === undefined
      ? []
      : [varintField(f.killEaterScoreType, item.kill_eater_score_type)]),
    ...(item.kill_eater_value === undefined
      ? []
      : [varintField(f.killEaterValue, item.kill_eater_value)]),
    ...(item.custom_name === undefined
      ? []
      : [bytesField(f.customName, Buffer.from(item.custom_name, "utf8"))]),
    ...(item.stickers ?? []).map((sticker) => bytesField(f.stickers, stickerMessage(sticker))),
  ];
  const charm = charmMessage(item);
  if (charm !== null) fields.push(bytesField(f.keychains, charm));
  return `${INSPECT_LINK.urlPrefix}${mask(concat(fields))}`;
}
