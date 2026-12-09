export const LENS_ROTATION_MS = 4200;
/** Desktop width the app renders at: the app's 224px sidebar plus about 900px of page. */
export const LENS_CANVAS_WIDTH = 1120;
/** Never scale the app above its real size on wide screens. */
export const LENS_MAX_SCALE = 1;

/** Static stand-in for the app's account switcher, which needs the live account store. */
export const LENS_SIDEBAR_ACCOUNT = {
  name: "Sample account",
  hint: "Signed in · read-only demo",
} as const;

export const LENS_TABLIST_LABEL = "Product views";
export const LENS_ICON_SIZE = 16;
export const LENS_ICON_STROKE = 1.7;
export const LENS_REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

/** Keys the tablist handles; anything else is left to the browser. */
export const LENS_NAV_KEYS = {
  next: "ArrowRight",
  prev: "ArrowLeft",
  first: "Home",
  last: "End",
} as const;
