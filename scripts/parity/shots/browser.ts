/** Starts the browser from the Playwright that `site/` has installed. */
import { createRequire } from "node:module";
import { hash } from "node:crypto";
import type { Browser, Playwright, Route } from "./playwright.types.ts";
import { BROWSER_ARGS, BROWSER_CHANNEL, PLAYWRIGHT_HOME } from "./shots.config.ts";

export async function launchBrowser(): Promise<Browser> {
  const { chromium } = createRequire(PLAYWRIGHT_HOME)("playwright") as Playwright;
  return chromium.launch({ channel: BROWSER_CHANNEL, args: BROWSER_ARGS });
}

const HUES = 360;

/** A flat picture whose colour depends on the address, so a wrong image shows up as a difference. */
function placeholder(url: string): string {
  const digest = Number.parseInt(hash("sha1", url).slice(0, 6), 16);
  const fill = `hsl(${digest % HUES} 45% 55%)`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="256" height="192" viewBox="0 0 256 192"><rect x="28" y="36" width="200" height="120" rx="12" fill="${fill}"/><circle cx="${60 + (digest % 136)}" cy="96" r="24" fill="#fff" fill-opacity=".6"/></svg>`;
}

/** Nothing leaves the machine: images are drawn here, everything else (videos) is refused. */
export function answerExternal(route: Route): Promise<void> {
  const request = route.request();
  if (request.resourceType() !== "image") return route.abort();
  return route.fulfill({
    contentType: "image/svg+xml",
    headers: { "access-control-allow-origin": "*" },
    body: placeholder(request.url()),
  });
}
