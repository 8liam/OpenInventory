/** Stands in for `server/accounts/accounts.bootstrap.ts` in the benchmark bundle. */
import type { Database } from "../../server/db/db.types.ts";
import type { SavedSession } from "../../server/steam/session-file.ts";
import { PERF } from "./perf.config.ts";

export function bootstrapAccounts(db: Database): readonly SavedSession[] {
  db.addAccount(PERF.account.steamId);
  return [PERF.account];
}
