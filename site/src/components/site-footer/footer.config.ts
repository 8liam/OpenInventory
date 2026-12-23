import { footer, nav, site } from "../../data/site.config";
import type { FooterColumn } from "./footer.types";

/** Exact path from public/logo.svg (viewBox 0 0 500 500); inlined so it can take the accent fill. */
export const LOGO_PATH =
  "M59.1 340.8L67.3 306.5H95.5L77 266.1H105.2L86.7 225.8H114.9L96.3 185.4L99.7 171.3Q158.3 120.7 211.5 38.2Q210.4 104.7 192.5 171.3L151.9 340.8ZM50.8 375.1H143.6L122.8 461.8H30ZM186.2 340.8L194.4 306.5H222.6L204.1 266.1H232.3L213.8 225.8H242L223.4 185.4L226.8 171.3Q285.4 120.7 338.6 38.2Q337.5 104.7 319.6 171.3L279 340.8ZM177.9 375.1H270.7L249.9 461.8H157.1ZM377.2 74.5H470L448.7 163.2H355.9ZM347.7 197.5H440.5L377 461.8H284.2Z";
export const LOGO_VIEWBOX = "0 0 500 500";

export const footerConfig = {
  tagline: "Your inventory. Your history. Your computer.",
  homeLabel: `${site.name}, home`,
  navigationLabel: "Footer",
  columns: [
    { title: "Product", links: nav },
    {
      title: "Project",
      links: [
        { label: "GitHub", href: site.repo },
        { label: "Releases", href: `${site.repo}/releases` },
        { label: "Issues", href: `${site.repo}/issues` },
        { label: "License", href: `${site.repo}/blob/HEAD/LICENSE` },
      ],
    },
    {
      title: "Data",
      links: footer.links
        .filter((link) => link.href !== site.repo)
        .map((link) => ({
          ...link,
          label: link.label.replace(/^(Item data|Prices): /, ""),
        })),
    },
  ] satisfies FooterColumn[],
};
