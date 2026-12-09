export const WATCHLIST_SEARCH = {
  /** Wait after the last keystroke before asking the server, so typing sends one request. */
  debounceMs: 250,
  thumbSize: 32,
  iconSize: 14,
  clearKey: "Escape",
  inputClass:
    "h-9 w-full rounded-md border border-input bg-card px-2.5 placeholder:text-muted-foreground focus-visible:border-accent-ink sm:h-8 sm:max-w-md",
  listClass: "mt-2 max-h-80 divide-y overflow-y-auto rounded-md border bg-card",
  rowClass: "flex items-center justify-between gap-3 px-3 py-2",
  priceClass: "tabular shrink-0 text-sm text-muted-foreground",
  noteClass: "mt-2 text-sm text-muted-foreground",
  errorClass: "mt-2 text-sm text-destructive",
} as const;
