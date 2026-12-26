import type { ICONS } from "./icon.config";

export interface IconDrawing {
  solid: boolean;
  path: string;
}

export type IconName = keyof typeof ICONS;

export interface IconProps {
  name: IconName;
  class?: string;
}
