/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { stickerTooltipDetail } from "./sticker-tooltip.ts";

describe("stickerTooltipDetail", () => {
  it("shows the value when priced", () => {
    assert.match(stickerTooltipDetail({ price: 412.5 }, "USD") ?? "", /^Value .*412\.50/);
  });
  it("shows nothing when unpriced", () => {
    assert.equal(stickerTooltipDetail({ price: null }, "USD"), undefined);
  });
  it("shows nothing without a currency", () => {
    assert.equal(stickerTooltipDetail({ price: 3 }, undefined), undefined);
  });
});
