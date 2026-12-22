import type { UserEvent } from "@testing-library/user-event";
import type { ReactElement } from "react";

export type GoldenCase = {
  readonly ui: ReactElement;
  /** What the user does before the DOM is recorded. */
  readonly act?: (user: UserEvent, container: HTMLElement) => Promise<void>;
  /** Records React's server output: happy-dom drops styles it cannot parse, such as `max()`. */
  readonly server?: boolean;
  /** Records this element, which the case put outside its container, instead of the container. */
  readonly portal?: string;
};

export type GoldenCases = Readonly<Record<string, GoldenCase>>;
