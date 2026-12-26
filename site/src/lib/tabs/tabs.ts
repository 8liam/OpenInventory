import type { TabIds } from "./tabs.types";

/** The ids that tie a tab and its panel together. */
export const tabIds = (group: string, view: string): TabIds => ({
  tab: `${group}-tab-${view}`,
  panel: `${group}-${view}`,
});

/**
 * Rules for visitors without JavaScript, where each tab is a plain link to its panel: the linked
 * panel takes the place of the first one, and `open` styles its tab.
 */
export const linkedPanelCss = (
  group: string,
  views: readonly string[],
  styles: { open: string; closed: string },
): string => {
  const root = `[data-tabs=${group}]`;
  const rules = views.map((view) => {
    const { tab, panel } = tabIds(group, view);
    return `#${panel}:target{display:block}${root}:has(#${panel}:target) #${tab}{${styles.open}}`;
  });
  return `${root}:has(:target) :is([role=tabpanel]:not(:target)){display:none}${root}:has(:target) [role=tab]{${styles.closed}}${rules.join("")}`;
};
