import type { ItemView } from "../../lib/items/item.types.ts";
import type { ItemSortId } from "../../lib/items/item-sort.types.ts";

export type ItemGridSortId = ItemSortId;

export type ItemGridProps = {
  readonly items: readonly ItemView[];
  readonly currency: string;
  readonly showLocation?: boolean;
  /** The view scrolls back to the top when this changes. */
  readonly scrollKey?: string;
  /** Account names by SteamID. When given, cards say which account holds the item. */
  readonly accountNames?: ReadonlyMap<string, string>;
  readonly selected?: ReadonlySet<string>;
  readonly onSelectionChange?: (next: ReadonlySet<string>) => void;
};
