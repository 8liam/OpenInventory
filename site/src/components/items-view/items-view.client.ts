import { SAMPLE_ITEMS } from "../../data/sample/items.config";
import { find, findAll } from "../../utils/dom/dom";
import { foundText, ITEMS_VIEW } from "./items-view.config";
import type { SortKey } from "./items-view.types";

const toSortKey = (value: string | undefined): SortKey => (value === "float" ? "float" : "price");

/** Searches, filters and sorts the rows that are already in the table. */
export function startItemsView(root: HTMLElement): void {
  const shown = Number(root.dataset.rows);
  const body = find(root, "tbody", HTMLElement);
  const none = find(body, "[data-none]", HTMLElement);
  const total = find(root, "[role=status]", HTMLElement);
  const search = find(root, "input", HTMLInputElement);
  const place = find(root, "[data-filter=place]", HTMLSelectElement);
  const type = find(root, "[data-filter=type]", HTMLSelectElement);
  const sorters = findAll(root, "[data-sort]", HTMLButtonElement);
  const rows = findAll(body, "[data-item]", HTMLElement).flatMap((row) => {
    const item = SAMPLE_ITEMS[Number(row.dataset.item)];
    return item ? [{ row, item, name: `${item.weapon} ${item.skin}`.toLowerCase() }] : [];
  });

  let key: SortKey = "price";
  let ascending = false;

  const draw = (): void => {
    const words = search.value.trim().toLowerCase();
    const found = rows
      .filter(
        ({ item, name }) =>
          name.includes(words) &&
          (!place.value || item.place === place.value) &&
          (!type.value || item.type === type.value) &&
          (key === "price" || item.float !== null),
      )
      .sort((a, b) => ((a.item[key] ?? 0) - (b.item[key] ?? 0)) * (ascending ? 1 : -1));
    const visible = new Set(found.slice(0, shown));
    for (const entry of rows) entry.row.hidden = !visible.has(entry);
    body.append(...found.map(({ row }) => row));
    none.hidden = found.length > 0;
    const text =
      words || place.value || type.value ? foundText(found.length) : ITEMS_VIEW.total;
    if (total.textContent !== text) total.textContent = text;
  };

  root.addEventListener("input", draw);
  for (const sorter of sorters) {
    sorter.addEventListener("click", () => {
      const chosen = toSortKey(sorter.dataset.sort);
      // Clean floats and high prices are what people look for first.
      ascending = chosen === key ? !ascending : chosen === "float";
      key = chosen;
      for (const other of sorters) other.closest("th")?.removeAttribute("aria-sort");
      sorter.closest("th")?.setAttribute("aria-sort", ascending ? "ascending" : "descending");
      draw();
    });
  }
}
