export const COLLECT_CACHE = {
  /** One entry per account and price scope; the least recently used goes first. */
  maxEntries: 16,
  /** Serialised item lists are several MB each at 11k items, so only a few are kept. */
  maxBodies: 2,
} as const;
