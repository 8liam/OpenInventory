import { COPY } from "~/lib/copy/copy.config";
import { MARKETPLACES } from "~/lib/settings/settings.config";
import type { Marketplace } from "~/lib/settings/settings.types";
import type { WatchlistEntry } from "~/lib/watchlist/watchlist.types";
import type { WatchlistChange } from "./watchlist-table.types";

/**
 * The entry's price change since it was added. Only prices taken in the same currency and
 * marketplace compare; anything else would be a conversion or a different market, not a change.
 */
export function watchlistChange(
  entry: WatchlistEntry,
  currency: string,
  marketplace: string,
): WatchlistChange {
  const added = entry.addedPrice;
  if (added === null) return { status: "unknown", reason: COPY.watchlist.changeUnknown };
  if (entry.price === null) return { status: "unknown", reason: COPY.watchlist.changeNoPrice };
  if (added.currency !== currency || added.marketplace !== marketplace)
    return {
      status: "unknown",
      reason: COPY.watchlist.changeOtherScope(added.currency, marketplaceLabel(added.marketplace)),
    };
  const amount = entry.price - added.price;
  return { status: "known", amount, ratio: added.price === 0 ? null : amount / added.price };
}

function isMarketplace(value: string): value is Marketplace {
  return (MARKETPLACES as readonly string[]).includes(value);
}

/** A marketplace's display name; an id this build doesn't know shows as sent. */
function marketplaceLabel(id: string): string {
  return isMarketplace(id) ? COPY.settings.marketplaces[id] : id;
}
