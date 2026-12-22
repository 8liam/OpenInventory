import type { FixtureAccount } from "./fixture-items.ts";

/** `gateway.json`: what Steam would report, by SteamID. */
export type GatewayFile = Readonly<Record<string, FixtureAccount>>;

/** An `AuthState`, a `TransferState` and the like: passed through to the client as written. */
type Json = Readonly<Record<string, unknown>>;

export type ScenarioAccount = {
  readonly steamId: string;
  /** Starts idle, and becomes the snapshot below on the first `ensureConnected`. */
  readonly lazy?: boolean;
  /** Owns no items and no units. */
  readonly empty?: boolean;
  /** Units listed with `loaded: false`, whose contents are not served. */
  readonly unloadedUnits?: readonly string[];
  /** Laid over a ready, idle snapshot. */
  readonly snapshot?: {
    readonly auth?: Json;
    readonly loadingUnits?: boolean;
    readonly transfer?: Json;
    readonly syncError?: string;
  };
  /** Reconnecting fails with a 409 and this message. */
  readonly reconnectError?: string;
};

/** One entry of `scenarios.json`. */
export type Scenario = {
  readonly description: string;
  readonly accounts: readonly ScenarioAccount[];
  /** The QR sign-in when the server starts. */
  readonly login: Json;
  /** What starting a sign-in leads to; without it the state goes back to signed out. */
  readonly loginStart?: Json;
  /** The account that approves the sign-in as soon as it starts. */
  readonly loginAdds?: string;
  /** False leaves `seed.sql` out: catalog and prices only. */
  readonly seedRows?: boolean;
};
