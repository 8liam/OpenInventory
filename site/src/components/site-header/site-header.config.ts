import { faq, nav, site } from "../../data/site.config";
import { COPY, RELEASES_PAGE } from "../../lib/download/download.config";
import type { HeaderConfig } from "./site-header.types";

/** Data attributes the component script binds to; markup and script both read these. */
export const headerHooks = {
  root: "data-site-header",
  sentinel: "data-header-sentinel",
  menu: "data-header-menu",
  panel: "data-header-panel",
} as const;

/** State classes toggled by the component script and styled in sections/header.css. */
export const headerStates = {
  enhanced: "is-enhanced",
  scrolled: "is-scrolled",
  open: "is-open",
} as const;

export const headerConfig = {
  links: [...nav, { label: "FAQ", href: `#${faq.id}` }],
  github: "GitHub",
  selfHost: { label: "Self-host", href: "#selfhost" },
  download: { label: COPY.fallbackLabel, href: RELEASES_PAGE },
  menu: { open: "Open menu", close: "Close menu" },
  navigation: "Primary",
  mobileQuery: "(max-width: 63.99rem)",
} as const satisfies HeaderConfig;

export const headerBrand = {
  homeLabel: `${site.name}, home`,
  name: site.name,
  /** Exact path from public/logo.svg (source viewBox 0 0 500 500). The viewBox below crops to the glyph's bounds so it sizes by height. */
  markPath:
    "M59.1 340.8L67.3 306.5H95.5L77 266.1H105.2L86.7 225.8H114.9L96.3 185.4L99.7 171.3Q158.3 120.7 211.5 38.2Q210.4 104.7 192.5 171.3L151.9 340.8ZM50.8 375.1H143.6L122.8 461.8H30ZM186.2 340.8L194.4 306.5H222.6L204.1 266.1H232.3L213.8 225.8H242L223.4 185.4L226.8 171.3Q285.4 120.7 338.6 38.2Q337.5 104.7 319.6 171.3L279 340.8ZM177.9 375.1H270.7L249.9 461.8H157.1ZM377.2 74.5H470L448.7 163.2H355.9ZM347.7 197.5H440.5L377 461.8H284.2Z",
  markViewBox: "30 38 440 424",
  markWidth: 29,
  markHeight: 28,
} as const;
