type ElementType<T extends Element> = abstract new () => T;

/** Every match of the given element type. */
export const findAll = <T extends Element>(
  root: ParentNode,
  selector: string,
  type: ElementType<T>,
): T[] => [...root.querySelectorAll(selector)].filter((element): element is T => element instanceof type);

/** The first match. Throws when the markup and its script no longer agree. */
export function find<T extends Element>(
  root: ParentNode,
  selector: string,
  type: ElementType<T>,
): T {
  const element = root.querySelector(selector);
  if (!(element instanceof type)) throw new Error(`Nothing matches ${selector}`);
  return element;
}

/** Runs a demo's script on each of its places. One that fails leaves the others working. */
export function mount(selector: string, start: (root: HTMLElement) => void): void {
  for (const root of findAll(document, selector, HTMLElement)) {
    try {
      start(root);
    } catch (error) {
      console.error(error);
    }
  }
}

/** Marks one button of a group as pressed. */
export function press(buttons: readonly HTMLElement[], pressed: HTMLElement): void {
  for (const button of buttons) button.setAttribute("aria-pressed", String(button === pressed));
}
