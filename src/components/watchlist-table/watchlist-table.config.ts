import type {
  DataTableSortOption,
  FittableColumn,
  SortState,
} from "~/components/data-table/data-table.types";
import { COPY } from "~/lib/copy/copy.config";

const sorts = COPY.watchlist.sortOptions;

export const WATCHLIST_TABLE = {
  rowHeight: { wide: 56, narrow: 72 },
  thumbSize: 40,
  iconSize: 14,
  /**
   * Grid tracks. Owned hides first, then the change, when the table is narrow; compact rows keep
   * the item (with its change under the name), the price and the remove button.
   */
  columns: {
    item: { wide: { width: "4fr", minWidth: 208 }, narrow: { width: "minmax(0, 1fr)" } },
    price: { wide: { width: "1fr", minWidth: 96 }, narrow: { width: "92px" } },
    change: { width: "1.4fr", minWidth: 128, hidePriority: 2 },
    owned: { width: "0.6fr", minWidth: 64, hidePriority: 1 },
    remove: { width: "32px", minWidth: 32 },
  } satisfies Record<string, FittableColumn | { wide: FittableColumn; narrow: FittableColumn }>,
  initialSort: { columnId: "price", direction: "desc" } satisfies SortState,
  sortOptions: [
    { id: "price-desc", label: sorts.priceDesc, columnId: "price", direction: "desc" },
    { id: "price-asc", label: sorts.priceAsc, columnId: "price", direction: "asc" },
    { id: "change-desc", label: sorts.changeDesc, columnId: "change", direction: "desc" },
    { id: "change-asc", label: sorts.changeAsc, columnId: "change", direction: "asc" },
  ] satisfies readonly DataTableSortOption[],
  classes: {
    change: "inline-flex items-center gap-1 font-mono tabular-nums",
    up: "text-success",
    down: "text-destructive",
    ratio: "font-sans text-muted-foreground",
    unknown: "cursor-help text-muted-foreground",
    owned: "tabular text-muted-foreground",
    removeButton:
      "grid size-7 place-items-center rounded text-muted-foreground hover:bg-muted hover:text-foreground disabled:opacity-50",
    compactDetail: "mt-1 text-xs",
    error: "mb-2 text-sm text-destructive",
  },
} as const;
