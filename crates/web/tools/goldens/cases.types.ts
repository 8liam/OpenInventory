import type { UserEvent } from "@testing-library/user-event";
import type { ReactElement } from "react";

export type GoldenCase = {
  readonly ui: ReactElement;
  /** What the user does before the DOM is recorded. */
  readonly act?: (user: UserEvent, container: HTMLElement) => Promise<void>;
  /** Records React's server output: happy-dom drops styles it cannot parse, such as `max()`. */
  readonly server?: boolean;
};

export type GoldenCases = Readonly<Record<string, GoldenCase>>;
