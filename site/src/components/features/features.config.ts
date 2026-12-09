export const featuresConfig = {
  locale: "en-US",
  indexPadLength: 2,
  indexSeparator: "·",
  /** Delay (seconds) between a chapter's copy and its well when they reveal on scroll. */
  copyRevealDelaySeconds: 0.12,
  checkIconPath: "m5 10 3 3 7-7",
  /** Hydrate each demo about a screen ahead, so the work lands before it scrolls into view. */
  hydrateMargin: "800px",
} as const;
