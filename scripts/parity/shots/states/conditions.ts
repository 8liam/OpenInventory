/** What the app shows when an account, the server or a transfer is in some particular state. */
import { ACCOUNTS } from "../../parity.config.ts";
import type { ShotState } from "../shots.types.ts";

const json = (body: unknown) => ({
  contentType: "application/json",
  body: JSON.stringify(body),
});
const PAGE_DATA = /^\/api\/(items|dashboard|cases|tradeup|watchlist)/;

const SCENARIOS: readonly ShotState[] = [
  { name: "sign-in", path: "/", scenario: "no-accounts" },
  { name: "sign-in-qr", path: "/", scenario: "qr-pending" },
  { name: "sign-in-connecting", path: "/", scenario: "qr-connecting" },
  { name: "sign-in-error", path: "/", scenario: "login-error" },
  {
    name: "add-account",
    path: "/settings?tab=accounts",
    fresh: true,
    prepare: (page) => page.getByRole("button", { name: "Add account" }).first().click(),
  },
  {
    name: "add-account-qr",
    path: "/settings?tab=accounts",
    fresh: true,
    async prepare(page) {
      await page.getByRole("button", { name: "Add account" }).first().click();
      await page.getByRole("button", { name: "Show QR code" }).click();
      await page.getByRole("img", { name: /QR code/ }).waitFor();
    },
  },
  {
    name: "add-account-done",
    path: "/settings?tab=accounts",
    scenario: "add-account",
    fresh: true,
    async prepare(page) {
      await page.getByRole("button", { name: "Add account" }).first().click();
      await page.getByRole("button", { name: "Show QR code" }).click();
      await page.getByRole("button", { name: "Dismiss" }).waitFor();
    },
  },
  { name: "connecting", path: "/items", scenario: "connecting" },
  { name: "connecting-all", path: "/items", scenario: "connecting", account: "all" },
  { name: "account-error", path: "/items", scenario: "account-error" },
  { name: "account-error-all", path: "/", scenario: "account-error", account: "all" },
  { name: "account-error-settings", path: "/settings?tab=accounts", scenario: "account-error" },
  { name: "sync-error", path: "/", scenario: "sync-error" },
  { name: "loading-units", path: "/storage", scenario: "loading-units" },
  { name: "loading-units-dashboard", path: "/", scenario: "loading-units" },
  { name: "transfer-running", path: "/items", scenario: "transfer-running" },
  { name: "transfer-plan-running", path: "/storage", scenario: "plan-running" },
  { name: "transfer-failed", path: "/items", scenario: "transfer-failed" },
  { name: "transfer-done", path: "/items", scenario: "transfer-done" },
  ...["", "items", "storage", "cases", "terminals", "tradeup", "watchlist"].map(
    (route): ShotState => ({
      name: `empty-${route || "dashboard"}`,
      path: `/${route}`,
      scenario: "empty",
      account: ACCOUNTS.added,
    }),
  ),
];

/** Made in the browser, so they need nothing special from the server. */
const CONNECTION: readonly ShotState[] = [
  { name: "stream-dropped", path: "/", stream: "dropped" },
  { name: "stream-down", path: "/", stream: "down" },
  {
    name: "stream-incompatible",
    path: "/",
    api: [
      {
        path: /^\/api\/events$/,
        answer: { contentType: "text/event-stream", body: 'data: {"version":0}\n\n' },
      },
    ],
  },
  { name: "loading-shell", path: "/", api: [{ path: /^\/api\/events$/, answer: "hang" }] },
  ...["", "items", "storage", "cases", "terminals", "tradeup", "watchlist"].map(
    (route): ShotState => ({
      name: `loading-${route || "dashboard"}`,
      path: `/${route}`,
      api: [{ path: PAGE_DATA, answer: "hang" }],
    }),
  ),
  {
    name: "load-error",
    path: "/items",
    api: [{ path: PAGE_DATA, answer: "fail" }],
  },
  {
    name: "offer-empty",
    path: "/terminals",
    api: [
      {
        path: /^\/api\/terminals\/offer$/,
        answer: json({ offers: [], isFinalOffer: false, currency: "USD" }),
      },
    ],
  },
];

export const CONDITION_STATES: readonly ShotState[] = [...SCENARIOS, ...CONNECTION].map(
  (state) => ({ themes: ["light", "dark"], widths: [1440, 390], ...state }),
);
