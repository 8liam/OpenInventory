/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { crc32 } from "node:zlib";
import type { GcItem } from "../steam/steam.types.ts";
import { INSPECT_LINK, PREVIEW_FIELD } from "./inspect-link.config.ts";
import { buildInspectLink } from "./inspect-link.ts";

const STEAM_ID = "76561198000000000";
const ACCOUNT_ID = BigInt(STEAM_ID) - INSPECT_LINK.steamId64Base;

type Decoded = {
  varints: Map<number, bigint[]>;
  bytes: Map<number, Buffer[]>;
  floats: Map<number, number[]>;
};

/** Minimal protobuf reader, enough to check what the encoder wrote. */
function decode(buffer: Buffer): Decoded {
  const out: Decoded = { varints: new Map(), bytes: new Map(), floats: new Map() };
  let at = 0;
  const readVarint = (): bigint => {
    let result = 0n;
    let shift = 0n;
    for (;;) {
      const byte = buffer[at++] ?? 0;
      result |= BigInt(byte & 0x7f) << shift;
      if ((byte & 0x80) === 0) return result;
      shift += 7n;
    }
  };
  const push = <T>(map: Map<number, T[]>, key: number, value: T) =>
    map.set(key, [...(map.get(key) ?? []), value]);
  while (at < buffer.length) {
    const key = Number(readVarint());
    const field = key >> 3;
    const wire = key & 7;
    if (wire === 0) push(out.varints, field, readVarint());
    else if (wire === 5) {
      push(out.floats, field, buffer.readFloatLE(at));
      at += 4;
    } else {
      const length = Number(readVarint());
      push(out.bytes, field, buffer.subarray(at, at + length));
      at += length;
    }
  }
  return out;
}

function unmask(link: string): { payload: Buffer; checksumOk: boolean } {
  const hex = link.slice(INSPECT_LINK.urlPrefix.length);
  const raw = Buffer.from(hex, "hex");
  const body = raw.subarray(0, -4);
  const payload = body.subarray(1);
  const crc = BigInt(crc32(body));
  const expected = BigInt.asUintN(32, (crc & 0xffffn) ^ (BigInt(payload.length) * crc));
  return { payload, checksumOk: BigInt(raw.readUInt32BE(raw.length - 4)) === expected };
}

const item = (over: Partial<GcItem> = {}): GcItem => ({
  id: "30000000001",
  def_index: 7,
  paint_index: 282,
  paint_wear: 0.25,
  paint_seed: 661,
  quality: 4,
  rarity: 5,
  ...over,
});

describe("buildInspectLink", () => {
  it("is null for an item with no paint", () => {
    assert.equal(buildInspectLink(item({ paint_index: undefined }), STEAM_ID), null);
  });

  it("is null for a SteamID below the individual-account base", () => {
    assert.equal(buildInspectLink(item(), "1"), null);
  });

  it("is a steam:// link with an uppercase hex payload and a valid checksum", () => {
    const link = buildInspectLink(item(), STEAM_ID) ?? "";
    assert.ok(link.startsWith(INSPECT_LINK.urlPrefix));
    assert.match(link.slice(INSPECT_LINK.urlPrefix.length), /^[0-9A-F]+$/);
    assert.ok(unmask(link).checksumOk);
  });

  it("round-trips the item's identity and paint fields", () => {
    const link = buildInspectLink(item(), STEAM_ID) ?? "";
    const { payload } = unmask(link);
    const { varints } = decode(payload);
    const f = PREVIEW_FIELD;
    assert.equal(varints.get(f.accountId)?.[0], ACCOUNT_ID);
    assert.equal(varints.get(f.itemId)?.[0], 30000000001n);
    assert.equal(varints.get(f.defIndex)?.[0], 7n);
    assert.equal(varints.get(f.paintIndex)?.[0], 282n);
    assert.equal(varints.get(f.paintSeed)?.[0], 661n);
    assert.equal(varints.get(f.rarity)?.[0], 5n);
    assert.equal(varints.get(f.quality)?.[0], 4n);
    const wear = Buffer.alloc(4);
    wear.writeUInt32LE(Number(varints.get(f.paintWear)?.[0]));
    assert.equal(wear.readFloatLE(0), 0.25);
  });

  it("encodes stickers with their slot, id and wear", () => {
    const link =
      buildInspectLink(
        item({ stickers: [{ sticker_id: 99, slot: 2, wear: 0.5, scale: null }] }),
        STEAM_ID,
      ) ?? "";
    const stickers = decode(unmask(link).payload).bytes.get(PREVIEW_FIELD.stickers) ?? [];
    assert.equal(stickers.length, 1);
    const sticker = decode(stickers[0] ?? Buffer.alloc(0));
    assert.equal(sticker.varints.get(1)?.[0], 2n);
    assert.equal(sticker.varints.get(2)?.[0], 99n);
    assert.equal(sticker.floats.get(3)?.[0], 0.5);
    assert.equal(sticker.floats.get(4), undefined);
  });

  it("encodes the custom name and an attached charm", () => {
    const value = (n: number) => {
      const bytes = Buffer.alloc(4);
      bytes.writeUInt32LE(n);
      return bytes;
    };
    const link =
      buildInspectLink(
        item({
          custom_name: "Daily",
          attribute: [
            { def_index: INSPECT_LINK.attribute.charmId, value_bytes: value(12) },
            { def_index: INSPECT_LINK.attribute.charmPattern, value_bytes: value(345) },
          ],
        }),
        STEAM_ID,
      ) ?? "";
    const decoded = decode(unmask(link).payload);
    assert.equal(decoded.bytes.get(PREVIEW_FIELD.customName)?.[0]?.toString("utf8"), "Daily");
    const charm = decode(decoded.bytes.get(PREVIEW_FIELD.keychains)?.[0] ?? Buffer.alloc(0));
    assert.equal(charm.varints.get(2)?.[0], 12n);
    assert.equal(charm.varints.get(10)?.[0], 345n);
  });

  it("leaves unset optional fields out", () => {
    const link = buildInspectLink(item({ rarity: undefined, quality: undefined }), STEAM_ID) ?? "";
    const { varints } = decode(unmask(link).payload);
    assert.equal(varints.get(PREVIEW_FIELD.rarity), undefined);
    assert.equal(varints.get(PREVIEW_FIELD.quality), undefined);
  });
});
