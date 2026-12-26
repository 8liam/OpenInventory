import { findAll, press } from "../../utils/dom/dom";

export function startStorageView(root: HTMLElement): void {
  const units = findAll(root, "[data-unit]", HTMLButtonElement);
  const contents = findAll(root, "[data-contents]", HTMLElement);
  for (const unit of units) {
    unit.addEventListener("click", () => {
      press(units, unit);
      for (const content of contents) content.hidden = content.dataset.contents !== unit.dataset.unit;
    });
  }
}
