import { formatMoney } from "../../utils/format.ts";
import { STICKER_TOOLTIP } from "./sticker-tooltip.config.ts";
import type { StickerView } from "./item.types.ts";

/** The line under a sticker's name in its hover tooltip: its market value, when known. */
export function stickerTooltipDetail(
  sticker: Pick<StickerView, "price">,
  currency: string | undefined,
): string | undefined {
  return sticker.price === null || currency === undefined
    ? undefined
    : `${STICKER_TOOLTIP.valueLabel} ${formatMoney(sticker.price, currency)}`;
}
