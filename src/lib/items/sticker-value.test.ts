/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { StickerView } from "./item.types.ts";
import { appliedStickersValue } from "./sticker-value.ts";

const sticker = (marketHashName: string, price: number | null): StickerView => ({
  name: marketHashName,
  imageUrl: null,
  marketHashName,
  price,
});

describe("appliedStickersValue", () => {
  it("is null with no priced stickers", () => {
    assert.equal(appliedStickersValue({ marketHashName: "AK", stickers: [] }), null);
    assert.equal(
      appliedStickersValue({ marketHashName: "AK", stickers: [sticker("S", null)] }),
      null,
    );
  });
  it("sums the priced stickers and ignores unpriced ones", () => {
    assert.equal(
      appliedStickersValue({
        marketHashName: "AK",
        stickers: [sticker("A", 10), sticker("B", 2.5), sticker("C", null)],
      }),
      12.5,
    );
  });
  it("skips a loose sticker that lists itself", () => {
    assert.equal(appliedStickersValue({ marketHashName: "S", stickers: [sticker("S", 5)] }), null);
  });
});
