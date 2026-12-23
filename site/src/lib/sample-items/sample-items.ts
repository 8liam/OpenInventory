import { SAMPLE_ITEMS } from "../../data/sample/items.config";
import type { PlaceId, SampleItem } from "../../data/sample/sample.types";

export const itemsIn = (place: PlaceId): SampleItem[] =>
  SAMPLE_ITEMS.filter((item) => item.place === place);

export const byPrice = (items: readonly SampleItem[]): SampleItem[] =>
  [...items].sort((a, b) => b.price - a.price);

/** The items with wear, cleanest first. */
export const byFloat = (items: readonly SampleItem[]): { item: SampleItem; float: number }[] =>
  items
    .flatMap((item) => (item.float === null ? [] : [{ item, float: item.float }]))
    .sort((a, b) => a.float - b.float);
