import type { IconName } from "../icon/icon.types";

export interface ViewTabsProps {
  group: string;
  label: string;
  /** The first one starts open. */
  tabs: readonly { view: string; label: string; icon: IconName }[];
}
