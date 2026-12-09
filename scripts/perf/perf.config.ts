/** Settings for the desktop benchmark. Scoring thresholds are fixed: changing them voids old scores. */
export const PERF = {
  account: { steamId: "76561198000000001", accountName: "bench", refreshToken: "bench" },
  /** Overridden by PERF_UNITS for the large-inventory stress run. */
  unitCount: Number(process.env.PERF_UNITS ?? 2),
  itemsPerUnit: 1000,
  inventoryItems: 1000,
  randomSeed: 7,
  snapshotHours: 2160,
  watchlistEntries: 20,
  currency: "USD",
  serverRuns: 7,
  electronRuns: 5,
  warmRequests: 20,
  searchText: "redline",
  scrollFrames: 120,
  scrollStepPx: 90,
  timeoutMs: 60_000,
  pollMs: 10,
  /** Renderer may reach the local server only, so image CDNs cannot skew timings. */
  hostRules: "MAP * ~NOTFOUND , EXCLUDE 127.0.0.1",
} as const;

export const OUT_DIR = "perf-out";

type Metric = {
  readonly label: string;
  readonly unit: "ms" | "KB" | "MB";
  readonly weight: number;
  /** At or below this the metric earns full weight. */
  readonly good: number;
  /** At or above this it earns nothing; linear in between. */
  readonly poor: number;
};

export const METRICS = {
  serverStart: { label: "Server cold start", unit: "ms", weight: 10, good: 300, poor: 2000 },
  launch: { label: "App launch to dashboard", unit: "ms", weight: 12, good: 1000, poor: 4000 },
  itemsApi: { label: "Items API (warm p50)", unit: "ms", weight: 8, good: 30, poor: 250 },
  dashboardApi: { label: "Dashboard API (warm p50)", unit: "ms", weight: 6, good: 30, poor: 250 },
  finderApi: { label: "Trade-up finder API (p50)", unit: "ms", weight: 3, good: 100, poor: 1000 },
  navigation: { label: "Page switch (median)", unit: "ms", weight: 6, good: 100, poor: 600 },
  search: { label: "Search keystroke to paint (p95)", unit: "ms", weight: 8, good: 50, poor: 200 },
  scroll: { label: "Scroll frame time (p95)", unit: "ms", weight: 6, good: 18, poor: 50 },
  initialJs: { label: "Startup JS (gzip)", unit: "KB", weight: 4, good: 150, poor: 500 },
  serverRss: { label: "Server memory (RSS)", unit: "MB", weight: 4, good: 150, poor: 600 },
  heap: { label: "Renderer JS heap", unit: "MB", weight: 3, good: 50, poor: 200 },
} as const satisfies Record<string, Metric>;

export type MetricId = keyof typeof METRICS;

/** Points lost per open, verified UI bug. UI bugs make up 30 of the 100 points. */
export const BUG_WEIGHT = { total: 30, high: 6, medium: 3, low: 1 } as const;
