import { MOVE_ITEMS } from "../../data/sample/items.config";
import { UNITS } from "../../data/sample/sample.config";
import { find, findAll, press } from "../../utils/dom/dom";
import { usd } from "../../utils/format/format";
import { dotRows } from "../app-unit/app-unit";
import { MOVE_DEMO, moveText } from "./move-demo.config";
import { fly } from "./move-demo.flight";
import type { MoveRow, MoveTarget } from "./move-demo.types";

const LANDED = "is-landed";
const MOVED = "is-moved";

const paint = ({ button, count, value }: MoveTarget): void => {
  const { full, rest } = dotRows(count);
  const dots = find(button, "[data-dots]", HTMLElement);
  dots.style.setProperty("--full", String(full));
  dots.style.setProperty("--rest", String(rest));
  find(button, "[data-count]", HTMLElement).textContent = String(count);
  find(button, "[data-value]", HTMLElement).textContent = usd(value);
};

/** Tick items, pick a unit, move them one by one, and put them back when none are left. */
export function startMoveDemo(root: HTMLElement): void {
  const go = find(root, ".move-demo__go", HTMLButtonElement);
  const status = find(root, "[role=status]", HTMLElement);
  const left = find(root, "[data-left]", HTMLElement);
  const rows: MoveRow[] = findAll(root, "[data-row]", HTMLElement).map((row, index) => ({
    row,
    box: find(row, "input", HTMLInputElement),
    thumb: find(row, ".item-thumb", HTMLElement),
    price: MOVE_ITEMS[index]?.price ?? 0,
    moved: false,
  }));
  const targets: MoveTarget[] = findAll(root, "[data-unit]", HTMLButtonElement).flatMap(
    (button, index) => {
      const id = MOVE_DEMO.units.ids[index];
      if (!id) return [];
      const start = UNITS[id];
      const thumbs = find(button, ".app-unit__thumbs", HTMLElement);
      return [{ button, thumbs, start, count: start.count, value: start.value }];
    },
  );
  const [first] = targets;
  if (!first) return;
  const firstThumbs = targets.map(({ thumbs }) => [...thumbs.children]);

  let target = first;
  let busy = false;

  const ticked = (): MoveRow[] => rows.filter(({ box, moved }) => box.checked && !moved);
  const allMoved = (): boolean => rows.every(({ moved }) => moved);
  // Stays focusable, so the keyboard keeps its place while items move.
  const allow = (allowed: boolean): void => go.setAttribute("aria-disabled", String(!allowed));

  const showChoice = (): void => {
    const items = ticked().length;
    allow(items > 0 || allMoved());
    go.textContent = allMoved() ? moveText.putBack : moveText.move(target.start.name);
    status.textContent = allMoved() ? moveText.allMoved : moveText.selected(items);
  };

  const countLeft = (): void => {
    left.textContent = String(
      MOVE_DEMO.inventory.items - rows.filter(({ moved }) => moved).length,
    );
  };

  const putBack = (): void => {
    for (const entry of rows) {
      entry.moved = false;
      entry.box.disabled = false;
      entry.row.classList.remove(MOVED);
    }
    targets.forEach((entry, index) => {
      entry.count = entry.start.count;
      entry.value = entry.start.value;
      entry.thumbs.replaceChildren(...(firstThumbs[index] ?? []));
      paint(entry);
    });
    countLeft();
    showChoice();
  };

  const land = (entry: MoveRow, unit: MoveTarget): void => {
    entry.moved = true;
    entry.box.checked = false;
    entry.box.disabled = true;
    entry.row.classList.add(MOVED);
    unit.count += 1;
    unit.value += entry.price;
    unit.thumbs.lastElementChild?.replaceWith(entry.thumb.cloneNode());
    paint(unit);
    unit.button.classList.add(LANDED);
    countLeft();
  };

  const moveAll = async (list: readonly MoveRow[], unit: MoveTarget): Promise<void> => {
    busy = true;
    allow(false);
    for (const [index, entry] of list.entries()) {
      status.textContent = moveText.moving(index + 1, list.length);
      await fly(entry.thumb, unit.thumbs, root);
      land(entry, unit);
    }
    busy = false;
    showChoice();
    status.textContent = moveText.moved(list.length, unit.start.name);
  };

  for (const entry of targets) {
    entry.button.addEventListener("animationend", () => entry.button.classList.remove(LANDED));
    entry.button.addEventListener("click", () => {
      if (busy) return;
      target = entry;
      press(
        targets.map(({ button }) => button),
        entry.button,
      );
      showChoice();
    });
  }
  for (const { box } of rows) {
    box.addEventListener("change", () => {
      if (!busy) showChoice();
    });
  }
  go.addEventListener("click", () => {
    if (busy) return;
    const list = ticked();
    if (list.length) void moveAll(list, target);
    else if (allMoved()) putBack();
  });
}
