export type AppReplacement = {
  readonly from: string;
  readonly to: string;
};

export type AppPatch = {
  /** Path relative to `src/app-ui/src/`. */
  readonly file: string;
  readonly replacements: readonly AppReplacement[];
};
