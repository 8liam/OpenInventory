/**
 * Loaded with `node --import` before `server/index.ts`. Freezes the clock, serves the price and
 * catalog feeds from the fixture, and swaps the two modules that talk to Steam for fixture ones.
 */
import { readFile } from "node:fs/promises";
import { registerHooks } from "node:module";
import { basename, join } from "node:path";
import { CLOCK_MS, PARITY_ENV, PATHS } from "../parity.config.ts";

const frozen = Number(process.env[PARITY_ENV.clockMs] ?? CLOCK_MS);
const RealDate = Date;
class FrozenDate extends RealDate {
  constructor(...args: [] | [number | string | Date]) {
    if (args.length === 0) super(frozen);
    // Spread keeps the multi-argument (year, month, ...) form working too.
    else super(...args);
  }
  static override now(): number {
    return frozen;
  }
}
globalThis.Date = FrozenDate as DateConstructor;

const FEED_HOST = "prices.csgotrader.app";
const CATALOG_HOST = "raw.githubusercontent.com";

globalThis.fetch = async (input) => {
  const url = new URL(input instanceof Request ? input.url : input);
  const dir =
    url.host === FEED_HOST ? PATHS.feeds : url.host === CATALOG_HOST ? PATHS.catalog : undefined;
  if (dir === undefined) throw new TypeError(`The parity fixture has no network: ${url.host}`);
  return new Response(await readFile(join(dir, basename(url.pathname))));
};

const REPLACED: readonly (readonly [RegExp, string])[] = [
  [/\/server\/steam\/steam\.real\.ts$/, "./gateway.ts"],
  [/\/server\/accounts\/qr-login\.ts$/, "./qr-login.ts"],
];
registerHooks({
  resolve(specifier, context, nextResolve) {
    const resolved = nextResolve(specifier, context);
    const match = REPLACED.find(([pattern]) => pattern.test(resolved.url));
    return match ? { ...resolved, url: new URL(match[1], import.meta.url).href } : resolved;
  },
});
