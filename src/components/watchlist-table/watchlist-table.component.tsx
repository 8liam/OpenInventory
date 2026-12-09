import { ChevronDown, ChevronUp, X } from "lucide-react";
import { useMemo, useState } from "react";
import { DataTable } from "~/components/data-table/data-table.component";
import type { DataTableColumn, DataTableCompact } from "~/components/data-table/data-table.types";
import { ItemLabel } from "~/components/item-label/item-label.component";
import { COPY } from "~/lib/copy/copy.config";
import { postJson } from "~/lib/storage/storage.client";
import { STORAGE_API } from "~/lib/storage/storage.config";
import type { WatchlistEntry, WatchlistRemoveRequest } from "~/lib/watchlist/watchlist.types";
import { cn } from "~/utils/cn";
import { formatInteger, formatMoney, formatPercent, formatSignedMoney } from "~/utils/format";
import { WATCHLIST_TABLE } from "./watchlist-table.config";
import type { WatchlistChange, WatchlistTableProps } from "./watchlist-table.types";
import { watchlistChange } from "./watchlist-table.utils";

const copy = COPY.watchlist;
const { classes } = WATCHLIST_TABLE;

function ChangeCell({ change, currency }: { change: WatchlistChange; currency: string }) {
  if (change.status === "unknown")
    return (
      <span className={classes.unknown} title={change.reason}>
        <span aria-hidden>{COPY.common.empty}</span>
        <span className="sr-only">{change.reason}</span>
      </span>
    );
  const up = change.amount >= 0;
  const Arrow = up ? ChevronUp : ChevronDown;
  return (
    <span className={cn(classes.change, up ? classes.up : classes.down)}>
      <Arrow size={WATCHLIST_TABLE.iconSize} aria-hidden />
      {formatSignedMoney(change.amount, currency)}
      {change.ratio !== null && (
        <span className={classes.ratio}>{formatPercent(change.ratio)}</span>
      )}
    </span>
  );
}

/** Watched market items: their price, how it moved since they were added, and how many are owned. */
export function WatchlistTable({ entries, currency, marketplace, onRemoved }: WatchlistTableProps) {
  const [removing, setRemoving] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState<string>();

  // A removed row stays disabled until the refetched list drops it, so it can't be removed twice.
  const [seenEntries, setSeenEntries] = useState(entries);
  if (seenEntries !== entries) {
    setSeenEntries(entries);
    const listed = new Set(entries.map((entry) => entry.marketHashName));
    setRemoving((current) => new Set([...current].filter((name) => listed.has(name))));
  }

  const changes = useMemo(
    () =>
      new Map(
        entries.map((entry) => [
          entry.marketHashName,
          watchlistChange(entry, currency, marketplace),
        ]),
      ),
    [entries, currency, marketplace],
  );

  const { columns, compact } = useMemo(() => {
    const sizes = WATCHLIST_TABLE.columns;
    const changeOf = (row: WatchlistEntry): WatchlistChange =>
      changes.get(row.marketHashName) ?? { status: "unknown", reason: copy.changeUnknown };

    async function remove(marketHashName: string) {
      setRemoving((current) => new Set(current).add(marketHashName));
      setError(undefined);
      try {
        const request: WatchlistRemoveRequest = { marketHashName };
        await postJson(STORAGE_API.watchlistRemove, request);
        onRemoved(marketHashName);
      } catch (failure) {
        const reason = failure instanceof Error ? failure.message : String(failure);
        setError(copy.removeFailed(marketHashName, reason));
        setRemoving((current) => {
          const next = new Set(current);
          next.delete(marketHashName);
          return next;
        });
      }
    }

    const item: Omit<DataTableColumn<WatchlistEntry>, "width" | "cell"> = {
      id: "item",
      header: copy.columns.item,
      sortValue: (r) => r.marketHashName,
    };
    const price: Omit<DataTableColumn<WatchlistEntry>, "width"> = {
      id: "price",
      header: copy.columns.price,
      align: "right",
      sortValue: (r) => r.price,
      cell: (r) => (r.price === null ? COPY.common.empty : formatMoney(r.price, currency)),
    };
    const change: DataTableColumn<WatchlistEntry> = {
      id: "change",
      header: copy.columns.change,
      align: "right",
      ...sizes.change,
      sortValue: (r) => {
        const value = changeOf(r);
        return value.status === "known" ? value.amount : null;
      },
      cell: (r) => <ChangeCell change={changeOf(r)} currency={currency} />,
    };
    const removeColumn: DataTableColumn<WatchlistEntry> = {
      id: "remove",
      header: copy.columns.actions,
      hideHeader: true,
      align: "right",
      ...sizes.remove,
      cell: (r) => (
        <button
          type="button"
          aria-label={copy.removeAria(r.marketHashName)}
          title={copy.remove}
          disabled={removing.has(r.marketHashName)}
          onClick={() => void remove(r.marketHashName)}
          className={classes.removeButton}
        >
          <X size={WATCHLIST_TABLE.iconSize} aria-hidden />
        </button>
      ),
    };
    const label = (r: WatchlistEntry) => (
      <ItemLabel
        name={r.marketHashName}
        imageUrl={r.imageUrl}
        rarityColor={r.rarityColor}
        size={WATCHLIST_TABLE.thumbSize}
        nameFit="single"
      />
    );
    const full: readonly DataTableColumn<WatchlistEntry>[] = [
      { ...item, ...sizes.item.wide, cell: label },
      { ...price, ...sizes.price.wide },
      change,
      {
        id: "owned",
        header: copy.columns.owned,
        align: "right",
        ...sizes.owned,
        sortValue: (r) => r.ownedCount,
        cell: (r) => <span className={classes.owned}>{formatInteger(r.ownedCount)}</span>,
      },
      removeColumn,
    ];
    const narrow: DataTableCompact<WatchlistEntry> = {
      columns: [
        {
          ...item,
          ...sizes.item.narrow,
          cell: (r) => (
            <ItemLabel
              name={r.marketHashName}
              imageUrl={r.imageUrl}
              rarityColor={r.rarityColor}
              size={WATCHLIST_TABLE.thumbSize}
              compactOnNarrow
              nameFit="single"
            >
              <div className={classes.compactDetail}>
                <ChangeCell change={changeOf(r)} currency={currency} />
              </div>
            </ItemLabel>
          ),
        },
        // The sort menu says "Price"; the header stays for screen readers only.
        { ...price, ...sizes.price.narrow, sortValue: undefined, hideHeader: true },
        removeColumn,
      ],
      rowHeight: WATCHLIST_TABLE.rowHeight.narrow,
      sortOptions: WATCHLIST_TABLE.sortOptions,
      sortLabel: copy.sortLabel,
    };
    return { columns: full, compact: narrow };
  }, [changes, currency, removing, onRemoved]);

  return (
    <>
      {error && (
        <p role="alert" className={classes.error}>
          {error}
        </p>
      )}
      <DataTable
        rows={entries}
        columns={columns}
        compact={compact}
        getRowKey={(row) => row.marketHashName}
        rowHeight={WATCHLIST_TABLE.rowHeight.wide}
        initialSort={WATCHLIST_TABLE.initialSort}
      />
    </>
  );
}
