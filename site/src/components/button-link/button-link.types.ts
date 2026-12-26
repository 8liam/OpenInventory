import type { HTMLAttributes } from "astro/types";
import type { IconName } from "../icon/icon.types";

export interface ButtonLinkProps extends Omit<HTMLAttributes<"a">, "class"> {
  href: string;
  label: string;
  /** Lets another element name the button together with its label. */
  labelId?: string;
  icon?: IconName;
  look?: "primary" | "secondary";
  size?: "regular" | "small";
}
