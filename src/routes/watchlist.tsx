import { createFileRoute } from "@tanstack/react-router";
import { Eye } from "lucide-react";
import { useCallback, useMemo, useState } from "react";
import { EmptyState } from "~/components/empty-state/empty-state.component";
import { LoadError } from "~/components/load-error/load-error.component";
import { PageHeader } from "~/components/page-header/page-header.component";
import { WatchlistSearch } from "~/components/watchlist-search/watchlist-search.component";
import { WatchlistTable } from "~/components/watchlist-table/watchlist-table.component";
import { COPY } from "~/lib/copy/copy.config";
import { usePriceQuery, useSettings } from "~/lib/settings/settings.store";
import { useRestoreFocusOnRecovery } from "~/lib/storage/recovered-focus.hooks";
import { useAppSnapshot, useRemoteData } from "~/lib/storage/storage.client";
import { STORAGE_API } from "~/lib/storage/storage.config";
import type { WatchlistResponse } from "~/lib/watchlist/watchlist.types";

export const Route = createFileRoute("/watchlist")({ component: WatchlistPage });

function WatchlistPage() {
  const currency = useSettings((s) => s.currency);
  const marketplace = useSettings((s) => s.marketplace);
  const priceQuery = usePriceQuery();
  const app = useAppSnapshot();
  // The watchlist is global, so it refetches on any account's push (owned counts move) and after
  // this page adds or removes an entry, since the server pushes nothing for those.
  // One counter that only ever grows, so a revision drop and an edit can't cancel out.
  const [refetches, setRefetches] = useState(0);
  const revision = useMemo(
    () => app.accounts.reduce((sum, account) => sum + account.snapshot.revision, app.revision),
    [app],
  );
  const [seenRevision, setSeenRevision] = useState(revision);
  if (seenRevision !== revision) {
    setSeenRevision(revision);
    setRefetches((count) => count + 1);
  }
  const data = useRemoteData<WatchlistResponse>(
    `${STORAGE_API.watchlist}?${priceQuery}`,
    refetches,
  );
  useRestoreFocusOnRecovery(data.status);
  const bump = useCallback(() => setRefetches((count) => count + 1), []);
  const entries = data.status === "ready" ? data.data.entries : undefined;
  const watched = useMemo(() => new Set(entries?.map((entry) => entry.marketHashName)), [entries]);
  const copy = COPY.watchlist;

  return (
    <>
      <PageHeader title={copy.pageTitle} description={copy.pageDescription} />
      <WatchlistSearch
        currency={currency}
        marketplace={marketplace}
        watched={watched}
        onAdded={bump}
      />
      <div className="flex min-h-0 flex-1 flex-col">
        {data.status === "loading" && (
          <p className="text-sm text-muted-foreground">{COPY.common.loading}</p>
        )}
        {data.status === "error" && (
          <LoadError message={data.message} onRetry={data.retry} retrying={data.retrying} />
        )}
        {data.status === "ready" &&
          (data.data.entries.length === 0 ? (
            <EmptyState icon={Eye} title={copy.emptyTitle} body={copy.emptyBody} />
          ) : (
            <WatchlistTable
              entries={data.data.entries}
              currency={data.data.currency}
              marketplace={data.data.marketplace}
              onRemoved={bump}
            />
          ))}
      </div>
    </>
  );
}
