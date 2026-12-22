import { SyncBanner } from "~/components/sync-banner/sync-banner.component";
import type { SyncBannerProps } from "~/components/sync-banner/sync-banner.types";
import type { GoldenCases } from "./cases.types";

const IDLE_SYNC: SyncBannerProps["sync"] = {
  state: "idle",
  pages: 0,
  events: 0,
  lastSyncAt: null,
  complete: true,
  message: null,
};
function sync(patch: Partial<SyncBannerProps["sync"]>, props: Partial<SyncBannerProps> = {}) {
  return (
    <SyncBanner
      sync={{ ...IDLE_SYNC, ...patch }}
      onSync={() => {}}
      requestPending={false}
      requestError={null}
      {...props}
    />
  );
}

/** None says when the last sync was: that depends on the time zone of whoever records it. */
export const SYNC_BANNER_CASES: GoldenCases = {
  "never run": { ui: sync({}) },
  running: { ui: sync({ state: "running", pages: 3, events: 12 }) },
  failed: { ui: sync({ state: "error", message: "Steam said no" }) },
  "request pending": { ui: sync({}, { requestPending: true }) },
  "request failed": { ui: sync({}, { requestError: "network" }) },
};
