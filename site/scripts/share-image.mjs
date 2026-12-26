#!/usr/bin/env node
/**
 * Makes public/og.jpg, the picture shown when someone shares the site. It opens the real landing
 * page and lays the hall, the logo, the title and the dashboard out as a card, so a new run always
 * matches the current design.
 *
 *   pnpm dev                          (or pnpm build && pnpm preview)
 *   node scripts/share-image.mjs [url]
 *
 * The size and the alt text are in src/data/site.config.ts.
 */
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const url = process.argv[2] ?? "http://localhost:4321/";
const file = fileURLToPath(new URL("../public/og.jpg", import.meta.url));
const size = { width: 1200, height: 630 };
const quality = 82;

const card = `
  .site-header nav, .site-header .button, .float-skins, .view-tabs, .hero .lede,
  .hero__actions, .hero__platforms { display: none !important; }
  .site-header__row { height: 150px; padding: 0 56px; }
  .site-header__brand { font-size: 34px; gap: 14px; }
  .site-header__brand .logo { width: 48px; }
  .hero { height: 630px; padding: 0; }
  .hero .scene { top: -46px; }
  .hero__intro { position: absolute; left: 54px; top: 206px; text-align: left; }
  .hero h1 { width: 5.4em; margin: 0; font-size: 86px; line-height: 1.02; }
  .hero .window { position: absolute; left: 556px; top: 64px; width: 500px; scale: 1.18; transform-origin: 0 0; }
`;

const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: size, reducedMotion: "reduce" });
  await page.goto(url, { waitUntil: "networkidle" });
  await page.addStyleTag({ content: card });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: file, type: "jpeg", quality });
  console.log(`Saved ${file}`);
} finally {
  await browser.close();
}
