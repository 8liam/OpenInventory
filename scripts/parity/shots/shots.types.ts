import type { Page, Role } from "./playwright.types.ts";
import type { Theme, Width } from "./shots.config.ts";

/** How requests to the app's own API are answered instead of by the server. */
export type ApiOverride = {
  /** Matched against the path, without the query. */
  readonly path: RegExp;
  /** "hang" never answers (skeletons), "fail" is a 500, anything else is sent as the body. */
  readonly answer: "hang" | "fail" | { readonly contentType: string; readonly body: string };
};

export type ShotState = {
  /** File name of the shot, so kebab-case. */
  readonly name: string;
  readonly path: string;
  /** A key of scenarios.json; "main" when left out. */
  readonly scenario?: string;
  /** SteamID or "all"; the main account when left out. */
  readonly account?: string;
  readonly view?: "list" | "grid";
  readonly settings?: Readonly<Record<string, string>>;
  /** Organiser rules of the main account, as the app stores them. */
  readonly rules?: readonly unknown[];
  readonly stream?: "live" | "dropped" | "down";
  readonly api?: readonly ApiOverride[];
  /** Uses the tall viewport, for pages that scroll. */
  readonly full?: boolean;
  readonly themes?: readonly Theme[];
  readonly widths?: readonly Width[];
  /** Changes what the server knows, so it gets a server of its own. */
  readonly fresh?: boolean;
  /** A role that has to be on screen after `prepare`, for what opens after a delay or a download. */
  readonly shows?: Role;
  /** Clicks and types until the state is on screen. */
  readonly prepare?: (page: Page, width: Width) => Promise<void>;
};

/** One screenshot: a state at one width in one theme. */
export type Shot = { readonly state: ShotState; readonly width: Width; readonly theme: Theme };

export type DomNode = {
  readonly depth: number;
  readonly tag: string;
  readonly class?: string;
  readonly attributes?: Readonly<Record<string, string>>;
  readonly style?: string;
  readonly flags?: readonly string[];
  readonly value?: string;
  readonly text?: string;
  readonly focused?: boolean;
  readonly scrollTop?: number;
};

export type PageRoot = {
  readonly attributes: Readonly<Record<string, string>>;
  readonly title: string;
  readonly path: string;
};

export type DomDump = { readonly root: PageRoot; readonly nodes: readonly DomNode[] };

/** `manifest.json`: every shot taken, with what the page's `<html>` looked like. */
export type Manifest = Readonly<Record<string, PageRoot>>;
