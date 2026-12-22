import type { UserEvent } from "@testing-library/user-event";
import type { ReactElement } from "react";
import type { FakeApi } from "~test/fake-api";

export type GoldenCase = {
  readonly ui: ReactElement;
  /** Sets up what the case needs before it is drawn. */
  readonly before?: () => void;
  /** What the user does before the DOM is recorded. */
  readonly act?: (user: UserEvent, container: HTMLElement) => Promise<void>;
  /** Records React's server output: happy-dom drops styles it cannot parse, such as `max()`. */
  readonly server?: boolean;
  /** Records this element, which the case put outside its container, instead of the container. */
  readonly portal?: string;
  /** Installs the server the case talks to. It has one account, which connects after mounting. */
  readonly api?: () => FakeApi;
};

export type GoldenCases = Readonly<Record<string, GoldenCase>>;
