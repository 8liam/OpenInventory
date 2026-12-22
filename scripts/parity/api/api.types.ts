/** A request as written in a suite. `{host}` in a header value becomes the server's own host:port. */
export type ApiRequest = {
  /** GET unless a body is given, which makes it a POST. */
  readonly method?: string;
  readonly path: string;
  readonly headers?: Readonly<Record<string, string>>;
  /** Sent as JSON with the matching content type. */
  readonly body?: unknown;
  /** Sent as written; the suite gives the content type itself. */
  readonly rawBody?: string;
  /** Pads the raw body with spaces to this many bytes, so goldens don't store a megabyte. */
  readonly padTo?: number;
};

export type ApiStep = ApiRequest & {
  readonly name: string;
  /** Holds an event stream open: reads a frame, then one more after each of `then`. */
  readonly stream?: {
    readonly then: readonly ApiRequest[];
    /** Also waits for the keep-alive comment, which takes 15 s. */
    readonly keepAlive?: boolean;
  };
};

/** Requests that share one freshly started server, in order. One suite is one golden file. */
export type ApiSuite = {
  readonly name: string;
  readonly scenario: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly webDir?: string;
  /** Run against the seeded database before the server starts. */
  readonly sql?: string;
  readonly steps: readonly ApiStep[];
};

export type RecordedResponse = {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;
  /** Parsed JSON, the text of any other body, or null for an empty one. */
  readonly body: unknown;
};

export type RecordedStep = {
  readonly name: string;
  readonly request: ApiRequest & Pick<ApiStep, "stream">;
  readonly response: RecordedResponse;
};

export type ApiGolden = Omit<ApiSuite, "steps" | "webDir"> & {
  readonly servesStaticSite: boolean;
  readonly exchanges: readonly RecordedStep[];
};
