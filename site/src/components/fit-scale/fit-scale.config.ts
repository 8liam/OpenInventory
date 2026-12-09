/**
 * Width-to-scale fitting for the embedded app canvases. An element opts in with
 * `data-fit="<canvas width>"` and gets `--fit` (its width over that canvas width) set before
 * first paint, so a scaled demo never renders at a placeholder size and snaps on hydration.
 */
export const FIT_SCALE = {
  attr: "data-fit",
  minAttr: "data-fit-min",
  maxAttr: "data-fit-max",
  boundAttr: "data-fit-bound",
  prop: "--fit",
} as const;
