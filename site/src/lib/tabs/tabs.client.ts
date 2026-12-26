import { find, findAll } from "../../utils/dom/dom";
import { ARROWS, TABS } from "./tabs.config";

/** Turns a list of links to panels into tabs: click, arrow keys, Home, End and Space. */
export function startTabs(root: HTMLElement): void {
  const list = find(root, "[role=tablist]", HTMLElement);
  const tabs = findAll(list, TABS.tab, HTMLAnchorElement);
  const shortcuts = findAll(root, TABS.shortcut, HTMLElement);
  const vertical = list.getAttribute("aria-orientation") === "vertical";
  const arrows: Record<string, number> = vertical ? ARROWS.vertical : ARROWS.horizontal;

  const open = (chosen: HTMLAnchorElement): void => {
    for (const tab of tabs) {
      const on = tab === chosen;
      tab.setAttribute("aria-selected", String(on));
      tab.tabIndex = on ? 0 : -1;
      document.getElementById(tab.getAttribute("aria-controls") ?? "")?.toggleAttribute("hidden", !on);
    }
    for (const shortcut of shortcuts) {
      shortcut.classList.toggle(TABS.shortcutOpen, shortcut.dataset.opensTab === chosen.id);
    }
  };

  const target = (key: string, from: number): HTMLAnchorElement | undefined => {
    if (key === " ") return tabs[from];
    if (key === "Home") return tabs[0];
    if (key === "End") return tabs.at(-1);
    const step = arrows[key];
    return step === undefined ? undefined : tabs[(from + step + tabs.length) % tabs.length];
  };

  tabs.forEach((tab, index) => {
    tab.addEventListener("click", (event) => {
      event.preventDefault();
      open(tab);
    });
    tab.addEventListener("keydown", (event) => {
      if (event.altKey || event.ctrlKey || event.metaKey) return;
      const next = target(event.key, index);
      if (!next) return;
      event.preventDefault();
      open(next);
      next.focus();
    });
  });
  for (const shortcut of shortcuts) {
    const tab = tabs.find(({ id }) => id === shortcut.dataset.opensTab);
    if (tab) shortcut.addEventListener("click", () => open(tab));
  }

  // A link to a panel opens it. Otherwise the tab the page was built with stays open.
  const start =
    tabs.find((tab) => tab.hash === location.hash) ??
    tabs.find((tab) => tab.getAttribute("aria-selected") === "true");
  if (start) open(start);
}
