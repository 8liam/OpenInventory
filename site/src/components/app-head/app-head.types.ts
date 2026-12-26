import type { IconName } from "../icon/icon.types";

export interface AppHeadProps {
  title: string;
  /** The default slot replaces it. */
  text?: string;
  /** A button of the real app. It does nothing here, so it is only drawn. */
  action?: { icon: IconName; label: string; wideOnly?: boolean };
}
