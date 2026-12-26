import type { IconDrawing } from "./icon.types";

export const ICON_ID_PREFIX = "i-";

/** Drawings on a 24 by 24 grid. `solid` icons are filled, the others are stroked. */
export const ICONS = {
  dashboard: {
    solid: false,
    path: "M3 3h7v9H3zM14 3h7v5h-7zM14 12h7v9h-7zM3 16h7v5H3z",
  },
  items: {
    solid: false,
    path: "m12 3 4.5 2.6v5.2L12 13.4l-4.5-2.6V5.6zM7.5 11 12 13.5v5L7.5 21 3 18.5v-5zM16.5 11 21 13.5v5L16.5 21 12 18.5v-5z",
  },
  storage: {
    solid: false,
    path: "M12 2.5 21 7.5v9l-9 5-9-5v-9zM3.3 7.5 12 12.5l8.7-5M12 12.5v9M7.5 5l9 5",
  },
  cases: {
    solid: false,
    path: "M12 22v-9M3 8l9 5 9-5-4-5-5 3-5-3zM5 12.5V17l7 4.5 7-4.5v-4.5",
  },
  terminals: {
    solid: false,
    path: "M4 5h16v11H4zM2 19.5h20",
  },
  tradeup: {
    solid: false,
    path: "M8 3 4 7l4 4M4 7h16M16 21l4-4-4-4M20 17H4",
  },
  watch: {
    solid: false,
    path: "M2 12c4-9 16-9 20 0-4 9-16 9-20 0zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  },
  settings: {
    solid: false,
    path: "M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  },
  refresh: {
    solid: false,
    path: "M20 11a8 8 0 0 0-14-4.5L3 9.5M3 4v5.5h5.5M4 13a8 8 0 0 0 14 4.5l3-3M21 20v-5.5h-5.5",
  },
  export: {
    solid: false,
    path: "M12 3v12m-5-5 5 5 5-5M4 19h16",
  },
  download: {
    solid: false,
    path: "M12 3v12m-5.5-5.5L12 15l5.5-5.5M4 16v4.5h16V16",
  },
  chevrons: {
    solid: false,
    path: "m8 9 4-4 4 4M8 15l4 4 4-4",
  },
  check: {
    solid: false,
    path: "m5 12.5 4.5 4.5L19 7.5",
  },
  github: {
    solid: true,
    path: "M12 1.5A10.5 10.5 0 0 0 8.7 22c.5.1.7-.2.7-.5v-1.9c-2.9.6-3.5-1.3-3.5-1.3-.5-1.2-1.2-1.5-1.2-1.5-1-.7.1-.7.1-.7 1 .1 1.6 1.1 1.6 1.1 1 1.6 2.5 1.2 3.1.9.1-.7.4-1.2.7-1.4-2.3-.3-4.8-1.2-4.8-5.2 0-1.1.4-2.1 1.1-2.8-.1-.3-.5-1.4.1-2.8 0 0 .9-.3 2.9 1.1a10 10 0 0 1 5.2 0c2-1.4 2.9-1.1 2.9-1.1.6 1.4.2 2.5.1 2.8.7.7 1.1 1.7 1.1 2.8 0 4-2.5 4.9-4.8 5.2.4.3.7 1 .7 2v2.8c0 .3.2.6.7.5A10.5 10.5 0 0 0 12 1.5z",
  },
  windows: {
    solid: true,
    path: "M3 3h8.5v8.5H3zM12.5 3H21v8.5h-8.5zM3 12.5h8.5V21H3zM12.5 12.5H21V21h-8.5z",
  },
  apple: {
    solid: true,
    path: "M17 12.7c0-2.4 2-3.6 2.1-3.7-1.1-1.7-2.9-1.9-3.5-1.9-1.5-.2-2.9.9-3.7.9-.8 0-1.9-.9-3.2-.9-1.6 0-3.1 1-4 2.4-1.7 3-.4 7.3 1.2 9.7.8 1.2 1.8 2.5 3 2.4 1.2 0 1.7-.8 3.2-.8s1.9.8 3.2.8c1.3 0 2.2-1.2 3-2.4.9-1.4 1.3-2.7 1.3-2.8 0 0-2.6-1-2.6-3.7zM14.6 5.6c.7-.8 1.1-1.9 1-3.1-1 0-2.2.7-2.9 1.5-.6.7-1.2 1.9-1 3 1.1.1 2.2-.6 2.9-1.4z",
  },
  linux: {
    solid: false,
    path: "M9 9.5C9 5 8.5 2.5 12 2.5S15 5 15 9.5c0 2 3 4 3 7.5 0 1.2-.3 2-.6 2.6M9 9.5c0 2-3 4-3 7.5 0 1.2.3 2 .6 2.6M10.5 6.5h.01M13.5 6.5h.01M10.5 9l1.5 1 1.5-1M4 19.5c1-1 1.5-2 2.5-1.5s2 2 2 3-1 1-2.5.5-2.5-1-2-2zM20 19.5c-1-1-1.5-2-2.5-1.5s-2 2-2 3 1 1 2.5.5 2.5-1 2-2zM9 21h6",
  },
} as const satisfies Record<string, IconDrawing>;
