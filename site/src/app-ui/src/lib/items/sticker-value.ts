import type { ItemView } from "./item.types.ts";

/**
 * Combined market value of the stickers applied to a weapon, or null when none is priced.
 * A loose sticker lists itself in `stickers`, and its own price already covers it, so it is skipped.
 */
export function appliedStickersValue(
  item: Pick<ItemView, "stickers" | "marketHashName">,
): number | null {
  let total = 0;
  let priced = false;
  for (const sticker of item.stickers) {
    if (sticker.price === null || sticker.marketHashName === item.marketHashName) continue;
    total += sticker.price;
    priced = true;
  }
  return priced ? total : null;
}
