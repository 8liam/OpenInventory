import { useVirtualizer } from "@tanstack/react-virtual";
import {
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
} from "react";
import { DATA_TABLE } from "~/components/data-table/data-table.config";
import { ItemGridCard } from "~/components/item-grid-card/item-grid-card.component";
import { cachedSort } from "~/components/data-table/data-table.utils";
import { Select } from "~/components/select/select.component";
import { itemRowKey } from "~/lib/items/item-key";
import { formatCount } from "~/utils/plural";
import { useSettings } from "~/lib/settings/settings.store";
import type { ItemView } from "~/lib/items/item.types";
import { cn } from "~/utils/cn";
import { ITEM_GRID } from "./item-grid.config";
import type { ItemGridProps, ItemGridSortId } from "./item-grid.types";
import { columnsFor, sortItems } from "./item-grid.utils";

/** The item table's card view: same panel, header strip and footer, with a virtualised card grid. */
export const ItemGrid = memo(function ItemGrid({
  items,
  currency,
  showLocation = true,
  accountNames,
  selected,
  onSelectionChange,
  scrollKey,
}: ItemGridProps) {
  const defaultSort = useSettings((state) => state.defaultSort);
  const [sort, setSort] = useState<ItemGridSortId>(defaultSort);
  // One sorter per sort choice; it keeps the ranks of its last full sort.
  const sortList = useMemo(() => {
    const ranks = new Map<ItemView, number>();
    return (all: readonly ItemView[]) => cachedSort(all, ranks, (list) => sortItems(list, sort));
  }, [sort]);
  const ordered = useMemo(() => sortList(items), [sortList, items]);
  const scrollRef = useRef<HTMLDivElement>(null);
  const selectAllRef = useRef<HTMLInputElement>(null);
  const [width, setWidth] = useState(0);
  const columns = columnsFor(width, ITEM_GRID.minCardWidth, ITEM_GRID.gap, ITEM_GRID.padding);
  const rowCount = Math.ceil(ordered.length / columns);
  const estimatedCardHeight = showLocation
    ? ITEM_GRID.estimatedCardHeight.withLocation
    : ITEM_GRID.estimatedCardHeight.withoutLocation;
  const selectable = selected !== undefined && onSelectionChange !== undefined;

  useLayoutEffect(() => {
    const element = scrollRef.current;
    if (!element) return;
    const measure = () => setWidth(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useLayoutEffect(() => {
    if (scrollRef.current) scrollRef.current.scrollTop = 0;
  }, [scrollKey, scrollRef]);

  const virtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => estimatedCardHeight,
    gap: ITEM_GRID.gap,
    overscan: ITEM_GRID.overscan,
    paddingStart: ITEM_GRID.padding,
    paddingEnd: ITEM_GRID.padding,
  });
  const virtualRows = virtualizer.getVirtualItems();

  const selectedCount = useMemo(
    () =>
      selected?.size
        ? ordered.reduce((n, item) => n + (selected.has(itemRowKey(item)) ? 1 : 0), 0)
        : 0,
    [ordered, selected],
  );
  const allSelected = ordered.length > 0 && selectedCount === ordered.length;
  useEffect(() => {
    if (selectAllRef.current)
      selectAllRef.current.indeterminate = selectedCount > 0 && !allSelected;
  }, [selectedCount, allSelected]);

  const toggle = useCallback(
    (key: string) => {
      if (!selected || !onSelectionChange) return;
      const next = new Set(selected);
      if (!next.delete(key)) next.add(key);
      onSelectionChange(next);
    },
    [selected, onSelectionChange],
  );

  // Roving focus over a windowed list: one card is tabbable; if it is scrolled out of the DOM the
  // first mounted card takes over so Tab still lands in the grid.
  const [activeIndex, setActiveIndex] = useState(0);
  const lastIndex = ordered.length - 1;
  const clampedActive = Math.min(activeIndex, Math.max(lastIndex, 0));
  const activeRow = Math.floor(clampedActive / columns);
  const activeMounted = virtualRows.some((row) => row.index === activeRow);
  const tabbableIndex = activeMounted ? clampedActive : (virtualRows[0]?.index ?? 0) * columns;
  const focusPending = useRef(false);

  useEffect(() => {
    if (!focusPending.current) return;
    const target = scrollRef.current?.querySelector<HTMLElement>(
      `[data-card-index="${clampedActive}"]`,
    );
    if (!target) return;
    focusPending.current = false;
    target.focus({ preventScroll: true });
    // Keep the outline and its offset inside the scroll viewport when moving upward.
    const viewport = scrollRef.current;
    if (!viewport) return;
    const card = target.getBoundingClientRect();
    const visible = viewport.getBoundingClientRect();
    if (card.top < visible.top + ITEM_GRID.focusInset)
      viewport.scrollTop += card.top - visible.top - ITEM_GRID.focusInset;
    else if (card.bottom > visible.bottom - ITEM_GRID.focusInset)
      viewport.scrollTop += card.bottom - visible.bottom + ITEM_GRID.focusInset;
  });

  function moveFocus(index: number) {
    const next = Math.max(0, Math.min(lastIndex, index));
    focusPending.current = true;
    setActiveIndex(next);
    virtualizer.scrollToIndex(Math.floor(next / columns));
  }

  function onCardKeyDown(event: KeyboardEvent<HTMLDivElement>, index: number, key: string) {
    // Keys from the checkbox inside the card keep their own behaviour.
    if (event.target !== event.currentTarget) return;
    const { keys } = ITEM_GRID;
    const pageRows = Math.max(
      1,
      Math.floor((scrollRef.current?.clientHeight ?? 0) / (estimatedCardHeight + ITEM_GRID.gap)),
    );
    if (event.key === keys.right) moveFocus(index + 1);
    else if (event.key === keys.left) moveFocus(index - 1);
    else if (event.key === keys.down) moveFocus(index + columns);
    else if (event.key === keys.up) moveFocus(index - columns);
    else if (event.key === keys.pageDown) moveFocus(index + pageRows * columns);
    else if (event.key === keys.pageUp) moveFocus(index - pageRows * columns);
    else if (event.key === keys.first) moveFocus(0);
    else if (event.key === keys.last) moveFocus(lastIndex);
    else if (keys.activate.includes(event.key) && selectable) toggle(key);
    else return;
    event.preventDefault();
  }

  return (
    <div className={cn(DATA_TABLE.frameClass, "min-h-[23rem]")}>
      <div className="flex h-11 shrink-0 items-center justify-between gap-3 border-b px-4 text-xs text-muted-foreground">
        {selectable ? (
          <label className="flex items-center gap-2">
            <input
              ref={selectAllRef}
              type="checkbox"
              checked={allSelected}
              onChange={(event) =>
                onSelectionChange(
                  event.target.checked ? new Set(ordered.map(itemRowKey)) : new Set(),
                )
              }
              aria-label={ITEM_GRID.selectAllLabel}
              className="size-4 accent-accent-ink"
            />
            {ITEM_GRID.selectAllText}
          </label>
        ) : (
          <span />
        )}
        <Select
          value={sort}
          ariaLabel={ITEM_GRID.sortLabel}
          className="w-48"
          options={ITEM_GRID.sorts}
          onChange={(id) => {
            const next = ITEM_GRID.sorts.find((option) => option.id === id);
            if (next) setSort(next.id);
          }}
        />
      </div>
      <div
        ref={scrollRef}
        className="min-h-0 flex-1 overflow-auto"
        role={ordered.length === 0 ? undefined : "grid"}
        aria-rowcount={ordered.length === 0 ? undefined : rowCount}
        aria-colcount={ordered.length === 0 ? undefined : columns}
        aria-multiselectable={ordered.length > 0 && selectable ? true : undefined}
      >
        {ordered.length === 0 ? (
          <div className="p-6 text-muted-foreground">{ITEM_GRID.emptyLabel}</div>
        ) : (
          <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
            {virtualRows.map((virtualRow) => (
              <div
                key={virtualRow.key}
                role="row"
                aria-rowindex={virtualRow.index + 1}
                data-index={virtualRow.index}
                ref={virtualizer.measureElement}
                className="absolute inset-x-0 top-0 grid"
                style={{
                  transform: `translateY(${virtualRow.start}px)`,
                  gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
                  gap: ITEM_GRID.gap,
                  padding: `0 ${ITEM_GRID.padding}px`,
                }}
              >
                {ordered
                  .slice(virtualRow.index * columns, virtualRow.index * columns + columns)
                  .map((item, offset) => {
                    const index = virtualRow.index * columns + offset;
                    const key = itemRowKey(item);
                    return (
                      <ItemGridCard
                        key={key}
                        item={item}
                        currency={currency}
                        showLocation={showLocation}
                        accountName={accountNames?.get(item.accountId)}
                        index={index}
                        selectable={selectable}
                        checked={selected?.has(key) ?? false}
                        checkboxVisible={selectedCount > 0}
                        tabIndex={index === tabbableIndex ? 0 : -1}
                        onToggle={() => toggle(key)}
                        onFocus={() => setActiveIndex(index)}
                        onKeyDown={(event) => onCardKeyDown(event, index, key)}
                      />
                    );
                  })}
              </div>
            ))}
          </div>
        )}
      </div>
      <div className="shrink-0 border-t px-4 py-1.5 text-xs text-muted-foreground">
        {formatCount(ordered.length, ITEM_GRID.count)}
      </div>
    </div>
  );
});
