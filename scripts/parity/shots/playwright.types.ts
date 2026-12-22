/**
 * The few Playwright calls the screenshot tool makes. Playwright is a dependency of `site/` only,
 * so its own types don't resolve from here.
 */
export type Role =
  | "button"
  | "cell"
  | "checkbox"
  | "combobox"
  | "dialog"
  | "group"
  | "heading"
  | "img"
  | "link"
  | "listbox"
  | "navigation"
  | "option"
  | "radio"
  | "region"
  | "row"
  | "searchbox"
  | "switch"
  | "textbox"
  | "tooltip"
  | "grid"
  | "table"
  | "alert"
  | "status"
  | "tab"
  | "list"
  | "listitem";

type RoleOptions = {
  readonly name?: string | RegExp;
  readonly exact?: boolean;
  readonly includeHidden?: boolean;
};

type Queries = {
  getByRole(role: Role, options?: RoleOptions): Locator;
  getByText(text: string | RegExp, options?: { readonly exact?: boolean }): Locator;
  getByLabel(text: string | RegExp, options?: { readonly exact?: boolean }): Locator;
};

export type Locator = Queries & {
  click(): Promise<void>;
  hover(): Promise<void>;
  focus(): Promise<void>;
  fill(text: string): Promise<void>;
  check(): Promise<void>;
  press(key: string): Promise<void>;
  waitFor(options?: { readonly state?: "visible" | "hidden" }): Promise<void>;
  scrollIntoViewIfNeeded(): Promise<void>;
  first(): Locator;
  nth(index: number): Locator;
  count(): Promise<number>;
};

export type Route = {
  request(): { url(): string; resourceType(): string };
  fulfill(response: {
    readonly status?: number;
    readonly contentType?: string;
    readonly headers?: Readonly<Record<string, string>>;
    readonly body?: string;
  }): Promise<void>;
  continue(): Promise<void>;
  abort(): Promise<void>;
};

export type Page = Queries & {
  readonly clock: { setFixedTime(time: number): Promise<void> };
  readonly keyboard: { press(key: string): Promise<void> };
  readonly mouse: { move(x: number, y: number): Promise<void> };
  setDefaultTimeout(ms: number): void;
  goto(url: string): Promise<unknown>;
  reload(): Promise<unknown>;
  route(url: RegExp | ((url: URL) => boolean), handler: (route: Route) => unknown): Promise<void>;
  addInitScript<T>(script: (argument: T) => void, argument: T): Promise<void>;
  evaluate<T, A>(script: (argument: A) => T | Promise<T>, argument: A): Promise<T>;
  screenshot(options: {
    readonly animations: "disabled";
    readonly caret: "hide";
    readonly scale: "css";
  }): Promise<Buffer>;
  on(event: "pageerror", listener: (error: Error) => void): void;
  on(
    event: "request" | "requestfinished" | "requestfailed",
    listener: (request: { url(): string }) => void,
  ): void;
  close(): Promise<void>;
};

export type BrowserContext = { newPage(): Promise<Page>; close(): Promise<void> };

export type Browser = {
  newContext(options: {
    readonly viewport: { readonly width: number; readonly height: number };
    readonly deviceScaleFactor: number;
    readonly locale: string;
    readonly timezoneId: string;
    readonly reducedMotion: "reduce";
    readonly colorScheme: "light" | "dark";
  }): Promise<BrowserContext>;
  version(): string;
  close(): Promise<void>;
};

export type Playwright = {
  readonly chromium: {
    launch(options: {
      readonly channel: string;
      readonly args: readonly string[];
    }): Promise<Browser>;
  };
};
