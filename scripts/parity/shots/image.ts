/** Image work done on a canvas in the browser, which saves a native dependency. */
import { diffImages, encodeWebp } from "./page/image.js";
import type { Browser, Page } from "./playwright.types.ts";

export type PixelResult = {
  readonly differing: number;
  readonly total: number;
  /** The candidate, faded, with every differing pixel in red. Only made when something differs. */
  readonly overlay?: Buffer;
};

export type ImageTool = {
  readonly toWebp: (png: Buffer) => Promise<Buffer>;
  readonly diff: (reference: Buffer, candidate: Buffer) => Promise<PixelResult>;
};

export async function openImageTool(browser: Browser): Promise<ImageTool> {
  const context = await browser.newContext({
    viewport: { width: 100, height: 100 },
    deviceScaleFactor: 1,
    locale: "en-US",
    timezoneId: "UTC",
    reducedMotion: "reduce",
    colorScheme: "light",
  });
  const page: Page = await context.newPage();
  return {
    toWebp: async (png) =>
      Buffer.from(await page.evaluate(encodeWebp, png.toString("base64")), "base64"),
    async diff(reference, candidate) {
      const { overlay, ...counts } = await page.evaluate(diffImages, {
        a: reference.toString("base64"),
        b: candidate.toString("base64"),
      });
      return overlay ? { ...counts, overlay: Buffer.from(overlay, "base64") } : counts;
    },
  };
}
