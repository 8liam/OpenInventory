import * as z from "zod/mini";
import { MARKETPLACES } from "../../src/lib/settings/settings.config.ts";
import { WATCHLIST_LIMITS } from "../../src/lib/watchlist/watchlist.config.ts";
import type {
  WatchlistAddRequest,
  WatchlistRemoveRequest,
} from "../../src/lib/watchlist/watchlist.types.ts";
import { CONTROL_CHARACTERS, CURRENCY_PATTERN } from "../server.config.ts";
import { WATCHLIST_ERRORS } from "./watchlist.config.ts";
import type { Parsed } from "./watchlist.types.ts";

const marketHashNameSchema = z.string().check(
  z.minLength(1),
  z.maxLength(WATCHLIST_LIMITS.marketHashNameMaxLength),
  z.refine((name) => !CONTROL_CHARACTERS.test(name) && name.trim() === name),
);

const addSchema = z.object({
  marketHashName: marketHashNameSchema,
  currency: z.string().check(z.regex(CURRENCY_PATTERN)),
  marketplace: z.enum(MARKETPLACES),
});

/** The add request with its marketplace narrowed to a known one; still a `WatchlistAddRequest`. */
export type ParsedWatchlistAdd = z.infer<typeof addSchema> & WatchlistAddRequest;

const removeSchema = z.object({ marketHashName: marketHashNameSchema });

function fail<T>(error: string): Parsed<T> {
  return { ok: false, error };
}

export function parseWatchlistAddRequest(body: unknown): Parsed<ParsedWatchlistAdd> {
  const parsed = addSchema.safeParse(body);
  return parsed.success ? { ok: true, value: parsed.data } : fail(WATCHLIST_ERRORS.invalidRequest);
}

export function parseWatchlistRemoveRequest(body: unknown): Parsed<WatchlistRemoveRequest> {
  const parsed = removeSchema.safeParse(body);
  return parsed.success ? { ok: true, value: parsed.data } : fail(WATCHLIST_ERRORS.invalidName);
}

/** The `q=` search parameter, trimmed. Missing means empty; too short is fine (no results), too long is not. */
export function parseWatchlistQuery(raw: string | null): Parsed<string> {
  const query = (raw ?? "").trim();
  return query.length > WATCHLIST_LIMITS.searchMaxLength
    ? fail(WATCHLIST_ERRORS.queryTooLong)
    : { ok: true, value: query };
}
