/** The Playwright calls these tools make. It is a dependency of `site/` only, as in parity. */
type Box = {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
};

type Locator = {
  first(): Locator;
  boundingBox(): Promise<Box | null>;
  ariaSnapshot(): Promise<string>;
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

export type DevTools = {
  send(method: string, parameters?: Readonly<Record<string, unknown>>): Promise<unknown>;
};

export type Page = {
  readonly mouse: {
    move(x: number, y: number): Promise<void>;
    click(x: number, y: number): Promise<void>;
  };
  readonly keyboard: { press(key: string): Promise<void> };
  readonly touchscreen: { tap(x: number, y: number): Promise<void> };
  getByRole(role: string, options?: { name?: string; exact?: boolean }): Locator;
  getByText(text: string, options?: { exact?: boolean }): Locator;
  locator(selector: string): Locator;
  setDefaultTimeout(ms: number): void;
  goto(url: string): Promise<unknown>;
  setContent(html: string): Promise<void>;
  route(url: (url: URL) => boolean, handler: (route: Route) => unknown): Promise<void>;
  addInitScript<T>(script: (argument: T) => void, argument: T): Promise<void>;
  evaluate<T, A>(script: string | ((argument: A) => T | Promise<T>), argument?: A): Promise<T>;
  waitForFunction<A>(script: string | ((argument: A) => unknown), argument?: A): Promise<unknown>;
  screenshot(options?: {
    readonly fullPage?: boolean;
    readonly clip?: Box;
    readonly scale?: "css";
  }): Promise<Buffer>;
  on(event: "pageerror", listener: (error: Error) => void): void;
  on(event: "console", listener: (message: { type(): string; text(): string }) => void): void;
  on(
    event: "request" | "requestfinished" | "requestfailed",
    listener: (request: { url(): string }) => void,
  ): void;
};

export type BrowserContext = {
  newPage(): Promise<Page>;
  newCDPSession(page: Page): Promise<DevTools>;
  close(): Promise<void>;
};

export type Browser = {
  newContext(options: {
    readonly viewport: { readonly width: number; readonly height: number };
    readonly deviceScaleFactor?: number;
    readonly locale?: string;
    readonly timezoneId?: string;
    readonly reducedMotion?: "reduce" | "no-preference";
    readonly colorScheme?: "light" | "dark";
    readonly hasTouch?: boolean;
    readonly isMobile?: boolean;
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
