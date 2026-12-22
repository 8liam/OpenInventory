import type { UserEvent } from "@testing-library/user-event";
import type { ReactElement } from "react";

export type GoldenCase = {
  readonly ui: ReactElement;
  /** What the user does before the DOM is recorded. */
  readonly act?: (user: UserEvent, container: HTMLElement) => Promise<void>;
};

export type GoldenCases = Readonly<Record<string, GoldenCase>>;
