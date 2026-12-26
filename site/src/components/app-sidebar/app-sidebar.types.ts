import type { IconName } from "../icon/icon.types";

export interface AppSidebarProps {
  /** The tab group whose tabs the entries open. */
  group: string;
  /** The entry that starts open. */
  open: string;
}

export interface SidebarEntry {
  icon: IconName;
  label: string;
  /** The view it opens. Entries without one are only shown. */
  view?: string;
}
